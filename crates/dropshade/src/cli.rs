//! Hands command-line requests to a running Dropshade or to the GNOME Shell extension, so that
//! there is only ever one instance.

use std::path::Path;

use zbus::Connection;

use crate::app::Startup;
use crate::background;
use crate::ipc::NewTab;
use crate::ipc::client::{self, AppProxy, Presence, Visibility};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    Visibility(Visibility),
    /// Start without showing the window, unless Dropshade is already running or on call.
    Background,
    NewTab(NewTab),
    SaveLayout(String),
    LoadLayout(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Handled,
    /// Nobody else can serve the request: start the app in this process.
    RunHere {
        startup: Startup,
        show: bool,
    },
}

/// The line that runs `args` in a tab's shell, or `None` without any. The command takes the
/// shell's place, so the tab closes when it ends, also when Ctrl+C ends it; with `hold` it
/// returns to the shell instead.
pub fn command_line(args: &[String], hold: bool) -> Result<Option<String>, String> {
    if args.is_empty() {
        return Ok(None);
    }
    // The line is typed, and quotes do not keep a shell from acting on a typed Tab or Ctrl+C.
    if args.iter().any(|arg| arg.contains(is_typed_as_a_key)) {
        return Err("the command contains control characters".to_owned());
    }
    let line = shlex::try_join(args.iter().map(String::as_str))
        .map_err(|error| format!("cannot quote the command: {error}"))?;
    Ok(Some(if hold { line } else { format!("exec {line}") }))
}

fn is_typed_as_a_key(character: char) -> bool {
    character.is_control() && character != '\n'
}

/// Who should serve a request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Plan {
    RunHere,
    Shell(Visibility),
    App(Visibility),
    /// Ask the running app for a new tab or layout.
    AppFollowUp,
    /// Let the extension start the app, then send the follow-up to the new instance.
    LaunchThenFollowUp,
    /// Start the app in a process of its own, then send it the follow-up.
    StartThenFollowUp,
    Nothing,
    NotRunning,
}

fn decide(request: &Request, presence: Presence, launched_by_shell: bool) -> Plan {
    if launched_by_shell {
        return Plan::RunHere;
    }
    match request {
        Request::Background if presence.shell || presence.app => Plan::Nothing,
        Request::Visibility(action) if presence.shell => Plan::Shell(*action),
        Request::Visibility(action) if presence.app => Plan::App(*action),
        Request::Visibility(Visibility::Hide) => Plan::Nothing,
        Request::NewTab(_) | Request::LoadLayout(_) | Request::SaveLayout(_) if presence.app => {
            Plan::AppFollowUp
        }
        Request::SaveLayout(_) => Plan::NotRunning,
        Request::NewTab(_) | Request::LoadLayout(_) if presence.shell => Plan::LaunchThenFollowUp,
        Request::NewTab(NewTab {
            command: Some(_), ..
        }) => Plan::StartThenFollowUp,
        Request::Visibility(_)
        | Request::Background
        | Request::NewTab(_)
        | Request::LoadLayout(_) => Plan::RunHere,
    }
}

/// Serves `request` through D-Bus if possible. Without a session bus the app simply runs here.
/// `config` is the configuration file for an instance this has to start.
pub fn hand_off(
    request: &Request,
    config: Option<&Path>,
    launched_by_shell: bool,
) -> Result<Outcome, String> {
    let run_here = || Outcome::RunHere {
        startup: match request {
            Request::NewTab(NewTab {
                cwd: Some(directory),
                ..
            }) => Startup::Directory(directory.clone()),
            Request::LoadLayout(name) => Startup::Layout(name.clone()),
            Request::NewTab(_)
            | Request::Visibility(_)
            | Request::Background
            | Request::SaveLayout(_) => Startup::Default,
        },
        show: *request != Request::Background,
    };
    runtime()?.block_on(async {
        let connection = match Connection::session().await {
            Ok(connection) => connection,
            Err(error) if runs_a_command(request) => {
                return Err(format!("running a command needs a session bus: {error}"));
            }
            Err(_) => return Ok(run_here()),
        };
        let presence = client::presence(&connection)
            .await
            .map_err(|error| error.to_string())?;
        let plan = decide(request, presence, launched_by_shell);
        if plan == Plan::NotRunning {
            return Err("Dropshade is not running".to_owned());
        }
        execute(&connection, plan, request, config)
            .await
            .map_err(|error| error.to_string())?;
        Ok(if plan == Plan::RunHere {
            run_here()
        } else {
            Outcome::Handled
        })
    })
}

fn runs_a_command(request: &Request) -> bool {
    matches!(request, Request::NewTab(tab) if tab.command.is_some())
}

pub fn runtime() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("cannot start the async runtime: {error}"))
}

async fn execute(
    connection: &Connection,
    plan: Plan,
    request: &Request,
    config: Option<&Path>,
) -> zbus::Result<()> {
    match plan {
        Plan::RunHere | Plan::Nothing | Plan::NotRunning => Ok(()),
        Plan::Shell(action) => client::shell(connection, action).await,
        Plan::App(action) => client::app(connection, action).await,
        Plan::AppFollowUp => follow_up(connection, request).await,
        Plan::LaunchThenFollowUp => {
            if matches!(request, Request::NewTab(tab) if !tab.show) {
                client::shell_launch_hidden(connection).await?;
            } else {
                client::shell(connection, Visibility::Show).await?;
            }
            background::wait_for_app(connection, None).await?;
            follow_up(connection, request).await
        }
        Plan::StartThenFollowUp => {
            background::start(connection, config).await?;
            follow_up(connection, request).await
        }
    }
}

async fn follow_up(connection: &Connection, request: &Request) -> zbus::Result<()> {
    let app = AppProxy::new(connection).await?;
    match request {
        Request::NewTab(NewTab { cwd, command, show }) => {
            let cwd = cwd
                .as_deref()
                .map(|dir| dir.to_string_lossy().into_owned())
                .unwrap_or_default();
            match command {
                Some(command) => app.new_tab_with_command(&cwd, command, *show).await,
                None => app.new_tab(&cwd).await,
            }
        }
        Request::SaveLayout(name) => app.save_layout(name).await,
        Request::LoadLayout(name) => app.load_layout(name).await,
        Request::Visibility(action) => client::app(connection, *action).await,
        Request::Background => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOBODY: Presence = Presence {
        app: false,
        shell: false,
    };
    const APP: Presence = Presence {
        app: true,
        shell: false,
    };
    const SHELL: Presence = Presence {
        app: false,
        shell: true,
    };
    const BOTH: Presence = Presence {
        app: true,
        shell: true,
    };

    fn show() -> Request {
        Request::Visibility(Visibility::Show)
    }

    #[test]
    fn the_extension_handles_visibility_when_present() {
        assert_eq!(decide(&show(), SHELL, false), Plan::Shell(Visibility::Show));
        assert_eq!(decide(&show(), BOTH, false), Plan::Shell(Visibility::Show));
    }

    #[test]
    fn a_running_app_handles_visibility_without_the_extension() {
        let toggle = Request::Visibility(Visibility::Toggle);
        assert_eq!(decide(&toggle, APP, false), Plan::App(Visibility::Toggle));
    }

    #[test]
    fn with_nobody_around_the_app_starts_here_except_for_hide() {
        assert_eq!(decide(&show(), NOBODY, false), Plan::RunHere);
        assert_eq!(
            decide(&Request::Visibility(Visibility::Hide), NOBODY, false),
            Plan::Nothing
        );
    }

    #[test]
    fn new_tabs_go_to_the_running_app_or_launch_it() {
        let new_tab = Request::NewTab(NewTab {
            cwd: Some("/tmp".into()),
            show: true,
            ..NewTab::default()
        });
        assert_eq!(decide(&new_tab, APP, false), Plan::AppFollowUp);
        assert_eq!(decide(&new_tab, BOTH, false), Plan::AppFollowUp);
        assert_eq!(decide(&new_tab, SHELL, false), Plan::LaunchThenFollowUp);
        assert_eq!(decide(&new_tab, NOBODY, false), Plan::RunHere);
    }

    #[test]
    fn a_command_never_turns_its_caller_into_the_app() {
        let run = Request::NewTab(NewTab {
            command: Some("htop".into()),
            ..NewTab::default()
        });
        assert_eq!(decide(&run, APP, false), Plan::AppFollowUp);
        assert_eq!(decide(&run, SHELL, false), Plan::LaunchThenFollowUp);
        assert_eq!(decide(&run, NOBODY, false), Plan::StartThenFollowUp);
    }

    fn line(args: &[&str], hold: bool) -> Result<Option<String>, String> {
        let args: Vec<String> = args.iter().map(|&arg| arg.to_owned()).collect();
        command_line(&args, hold)
    }

    #[test]
    fn arguments_reach_the_shell_quoted() {
        assert_eq!(line(&[], true), Ok(None));
        assert_eq!(
            line(&["sudo", "pacman", "-Syu"], true),
            Ok(Some("sudo pacman -Syu".into()))
        );
        assert_eq!(
            line(&["sh", "-c", "cd /tmp && ls $HOME"], true),
            Ok(Some("sh -c 'cd /tmp && ls $HOME'".into()))
        );
    }

    #[test]
    fn a_command_takes_the_place_of_the_shell_unless_held() {
        assert_eq!(line(&["htop"], false), Ok(Some("exec htop".into())));
        assert_eq!(line(&["htop"], true), Ok(Some("htop".into())));
        assert_eq!(line(&[], false), Ok(None));
    }

    #[test]
    fn control_characters_are_refused_except_line_breaks() {
        assert!(line(&["printf", "a\tb"], false).is_err());
        assert!(line(&["echo", "\u{3}"], false).is_err());
        assert!(line(&["sh", "-c", "echo a\necho b"], false).is_ok());
    }

    #[test]
    fn layouts_load_anywhere_but_only_a_running_app_can_save_one() {
        let load = Request::LoadLayout("work".into());
        assert_eq!(decide(&load, APP, false), Plan::AppFollowUp);
        assert_eq!(decide(&load, SHELL, false), Plan::LaunchThenFollowUp);
        assert_eq!(decide(&load, NOBODY, false), Plan::RunHere);
        let save = Request::SaveLayout("work".into());
        assert_eq!(decide(&save, APP, false), Plan::AppFollowUp);
        assert_eq!(decide(&save, SHELL, false), Plan::NotRunning);
        assert_eq!(decide(&save, NOBODY, false), Plan::NotRunning);
    }

    #[test]
    fn a_background_start_runs_only_when_nobody_else_can_show_the_terminal() {
        assert_eq!(decide(&Request::Background, NOBODY, false), Plan::RunHere);
        assert_eq!(decide(&Request::Background, APP, false), Plan::Nothing);
        assert_eq!(decide(&Request::Background, SHELL, false), Plan::Nothing);
        assert_eq!(decide(&Request::Background, BOTH, false), Plan::Nothing);
    }

    #[test]
    fn an_instance_launched_by_the_extension_always_runs() {
        assert_eq!(decide(&show(), BOTH, true), Plan::RunHere);
    }
}
