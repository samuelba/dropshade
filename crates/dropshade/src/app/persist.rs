//! Saving and restoring tabs: the automatic session and named layouts.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use dropshade_session::{
    self as sessions, PaneSnapshot, PaneTree, Snapshot, SplitDirection, TabSnapshot,
};
use iced::Task;
use iced::widget::pane_grid::{Axis, Node};

use super::session::Session;
use super::split::sync_title;
use super::{App, Message, PaneKey};
use crate::ipc::{Command, NewTab};
use crate::tabs::{self, Panes};

/// How many lines of each pane are kept for the next start.
const RESTORE_LINES: usize = 2_000;

/// How long session writes pause after a shell is killed by a signal.
const HOLD: Duration = Duration::from_secs(5);

/// Pauses session writes after a shell is killed by a signal.
///
/// At logout and shutdown systemd signals the shells together with Dropshade. Their tabs close
/// before the quit request arrives, and saving then would replace the session with what is left.
#[derive(Debug, Default)]
pub(super) struct SaveHold(Option<Instant>);

impl SaveHold {
    pub(super) fn start(&mut self, now: Instant) {
        self.0 = Some(now + HOLD);
    }

    pub(super) fn active(&self, now: Instant) -> bool {
        self.0.is_some_and(|until| now < until)
    }
}

/// Whether a shell's exit status means a signal ended it: no code, or 128 + SIGHUP or SIGTERM
/// from shells that exit with a code instead of re-raising.
pub(super) fn killed_by_signal(code: Option<i32>) -> bool {
    matches!(code, None | Some(129 | 143))
}

/// What the first tabs of a new instance are.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Startup {
    /// The configured layout, else the last session, else one tab.
    #[default]
    Default,
    /// The default tabs, then one more in this directory or the active tab's (`dropshade new-tab`
    /// without a session bus to reach another instance).
    NewTab(Option<PathBuf>),
    /// The default tabs, then those of a named layout (`dropshade layout load` without a session
    /// bus).
    Layout(String),
}

impl App {
    pub(super) fn startup_tabs(&mut self, startup: Startup) -> Task<Message> {
        let restored = self.default_tabs();
        let added = match startup {
            Startup::Default => return restored,
            Startup::NewTab(cwd) => self.command(Command::NewTab(NewTab {
                cwd,
                ..NewTab::default()
            })),
            Startup::Layout(name) => self.load_layout(&name),
        };
        Task::batch([restored, added])
    }

    fn default_tabs(&mut self) -> Task<Message> {
        let layout = self.config.session.layout.trim().to_owned();
        let snapshot = if layout.is_empty() {
            self.read_session()
        } else {
            self.read_layout(&layout)
        };
        clear_saved_scrollback();
        let restored = snapshot.filter(|snapshot| !snapshot.tabs.is_empty());
        match restored {
            Some(snapshot) => {
                self.saved = Some(snapshot.clone().without_scrollback());
                self.open_snapshot(&snapshot)
            }
            None => self.open_tab(self.settings.working_directory.clone()),
        }
    }

    /// Writes the session file if the tabs changed since the last save.
    pub(super) fn save_session(&mut self) {
        if !self.config.session.restore || self.save_hold.active(Instant::now()) {
            return;
        }
        let Some(path) = self.session_path.as_deref() else {
            return;
        };
        let snapshot = self.snapshot(false);
        if self.saved.as_ref() == Some(&snapshot) {
            return;
        }
        match sessions::save(path, &snapshot) {
            Ok(()) => self.saved = Some(snapshot),
            Err(error) => tracing::warn!(%error, "could not save the session"),
        }
    }

    /// Saves the session on quit, plus each pane's scrollback when that is turned on.
    pub(super) fn save_session_on_exit(&mut self) {
        if self.save_hold.active(Instant::now()) {
            return;
        }
        let keep = self.config.session.restore && self.config.session.restore_scrollback;
        match sessions::scrollback_dir() {
            Some(dir) if keep => {
                if let Err(error) = sessions::save_scrollback(&dir, &self.snapshot(true)) {
                    tracing::warn!(%error, "could not save the scrollback");
                }
            }
            _ => clear_saved_scrollback(),
        }
        self.save_session();
    }

    pub(super) fn save_layout(&mut self, name: &str) {
        let result = sessions::layouts_dir()
            .ok_or_else(|| "no config directory (HOME is not set)".to_owned())
            .and_then(|dir| sessions::layout_path(&dir, name).map_err(|error| error.to_string()))
            .and_then(|path| {
                sessions::save(&path, &self.snapshot(false)).map_err(|error| error.to_string())
            });
        if let Err(error) = result {
            tracing::warn!(%error, "could not save the layout");
            self.settings
                .warnings
                .push(format!("layout \"{name}\": {error}"));
        }
    }

    pub(super) fn load_layout(&mut self, name: &str) -> Task<Message> {
        match self.read_layout(name) {
            Some(snapshot) => self.open_snapshot(&snapshot),
            None => Task::none(),
        }
    }

    fn snapshot(&self, with_scrollback: bool) -> Snapshot {
        let dump = |session: &Session| {
            with_scrollback.then(|| session.terminal.dump_scrollback(RESTORE_LINES))
        };
        let active = self
            .tabs
            .active_id()
            .and_then(|id| self.tabs.index_of(id))
            .unwrap_or(0);
        let tabs = self
            .tabs
            .iter()
            .map(|tab| {
                let mut saved = TabSnapshot {
                    name: tab.custom_name.clone(),
                    ..TabSnapshot::default()
                };
                if tab.content.is_split() {
                    saved.panes = pane_list(&tab.content, &dump);
                } else if let Some(session) = tab.content.focused_content() {
                    saved.cwd = session.terminal.working_directory();
                    saved.scrollback = dump(session);
                }
                saved
            })
            .collect();
        Snapshot {
            active,
            tabs,
            ..Snapshot::default()
        }
    }

    /// Opens the tabs of a snapshot after the existing ones and activates its active tab.
    fn open_snapshot(&mut self, snapshot: &Snapshot) -> Task<Message> {
        let first = self.tabs.len();
        if let Some(last) = first.checked_sub(1) {
            self.tabs.activate_index(last);
        }
        let tasks: Vec<Task<Message>> = snapshot
            .tabs
            .iter()
            .map(|tab| self.open_saved_tab(tab))
            .collect();
        self.tabs.activate_index(first + snapshot.active_index());
        Task::batch(tasks)
    }

    fn open_saved_tab(&mut self, saved: &TabSnapshot) -> Task<Message> {
        let first = saved.panes.first();
        let directory = first
            .and_then(|pane| pane.cwd.as_deref())
            .or(saved.cwd.as_deref());
        let command = first.map_or(&saved.command, |pane| &pane.command);
        let replay = first.map_or(&saved.scrollback, |pane| &pane.scrollback);
        let count = self.tabs.len();
        let task = self.open_tab_with(
            existing_directory(directory),
            replay.clone(),
            command.clone(),
        );
        if self.tabs.len() == count {
            return task;
        }
        let Some(id) = self.tabs.active_id() else {
            return task;
        };
        if let Some(name) = &saved.name {
            self.tabs.rename(id, name);
        }
        let splits = self.open_saved_splits(id, saved);
        Task::batch([task, splits])
    }

    /// Splits a restored tab's first pane into the rest of its saved panes.
    fn open_saved_splits(&mut self, id: tabs::TabId, saved: &TabSnapshot) -> Task<Message> {
        let Some(first) = self.tabs.get(id).map(|tab| tab.content.focused()) else {
            return Task::none();
        };
        // The panes made so far, in list order.
        let mut made = vec![first];
        let mut tasks = Vec::new();
        for (index, pane) in saved.panes.iter().enumerate().skip(1) {
            let target = pane
                .of
                .unwrap_or(index)
                .checked_sub(1)
                .and_then(|of| made.get(of).copied());
            let (Some(target), Some(direction)) = (target, pane.split) else {
                break;
            };
            let directory = pane.cwd.as_deref().or(saved.cwd.as_deref());
            let Some((mut session, events)) =
                self.spawn_pane(existing_directory(directory), pane.scrollback.clone())
            else {
                break;
            };
            session.pending_command.clone_from(&pane.command);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "a share between 0.05 and 0.95 fits an f32"
            )]
            let ratio = (1.0 - pane.size.unwrap_or(0.5)) as f32;
            let Some(new) = self.tabs.get_mut(id).and_then(|tab| {
                tab.content
                    .split_pane(target, split_direction(direction), ratio, session)
            }) else {
                break;
            };
            made.push(new);
            let key = PaneKey { tab: id, pane: new };
            tasks.push(Task::run(events, move |event| Message::Term(key, event)));
        }
        let focused = saved
            .panes
            .iter()
            .position(|pane| pane.focus)
            .and_then(|index| made.get(index).copied());
        if let Some(tab) = self.tabs.get_mut(id) {
            if let Some(pane) = focused {
                tab.content.focus(pane);
            }
            sync_title(tab);
        }
        Task::batch(tasks)
    }

    /// The saved session, with its scrollback when that is turned on.
    fn read_session(&self) -> Option<Snapshot> {
        if !self.config.session.restore {
            return None;
        }
        let path = self.session_path.as_deref()?;
        let snapshot = sessions::load(path).unwrap_or_else(|error| {
            tracing::warn!(%error, "ignoring the saved session");
            None
        })?;
        match sessions::scrollback_dir() {
            Some(dir) if self.config.session.restore_scrollback => {
                Some(sessions::with_scrollback(&dir, snapshot))
            }
            _ => Some(snapshot),
        }
    }

    fn read_layout(&mut self, name: &str) -> Option<Snapshot> {
        let loaded = sessions::layouts_dir()
            .ok_or_else(|| "no config directory (HOME is not set)".to_owned())
            .and_then(|dir| sessions::layout_path(&dir, name).map_err(|error| error.to_string()))
            .and_then(|path| match sessions::load(&path) {
                Ok(Some(snapshot)) => Ok(snapshot),
                Ok(None) => Err(sessions::SessionError::UnknownLayout(name.to_owned()).to_string()),
                Err(error) => Err(error.to_string()),
            });
        match loaded {
            Ok(snapshot) => Some(snapshot),
            Err(error) => {
                tracing::warn!(%error, "could not load the layout");
                self.settings
                    .warnings
                    .push(format!("layout \"{name}\": {error}"));
                None
            }
        }
    }
}

/// Removes the scrollback saved for the next start, if any.
pub(super) fn clear_saved_scrollback() {
    if let Some(dir) = sessions::scrollback_dir()
        && let Err(error) = sessions::clear_scrollback(&dir)
    {
        tracing::warn!(%error, "could not remove the saved scrollback");
    }
}

/// A saved directory that still exists, with `~` expanded.
fn existing_directory(directory: Option<&Path>) -> Option<PathBuf> {
    directory
        .map(sessions::expand_home)
        .filter(|dir| dir.is_dir())
}

fn split_direction(direction: SplitDirection) -> tabs::SplitDirection {
    match direction {
        SplitDirection::Right => tabs::SplitDirection::Right,
        SplitDirection::Down => tabs::SplitDirection::Down,
    }
}

/// A split tab's panes as a saved list: each pane's directory, which one has the keyboard, and
/// the splits that rebuild the layout.
fn pane_list(
    panes: &Panes<Session>,
    dump: &impl Fn(&Session) -> Option<Vec<u8>>,
) -> Vec<PaneSnapshot> {
    let mut leaves = Vec::new();
    let tree = pane_tree(panes.layout(), panes, dump, &mut leaves);
    sessions::panes_from_tree(&tree, &leaves)
}

fn pane_tree(
    node: &Node,
    panes: &Panes<Session>,
    dump: &impl Fn(&Session) -> Option<Vec<u8>>,
    leaves: &mut Vec<PaneSnapshot>,
) -> PaneTree {
    match node {
        Node::Pane(pane) => {
            let session = panes.get(*pane);
            leaves.push(PaneSnapshot {
                cwd: session.and_then(|session| session.terminal.working_directory()),
                focus: *pane == panes.focused(),
                scrollback: session.and_then(dump),
                ..PaneSnapshot::default()
            });
            PaneTree::Pane(leaves.len() - 1)
        }
        Node::Split {
            axis, ratio, a, b, ..
        } => PaneTree::Split {
            direction: match axis {
                Axis::Vertical => SplitDirection::Right,
                Axis::Horizontal => SplitDirection::Down,
            },
            ratio: *ratio,
            first: Box::new(pane_tree(a, panes, dump, leaves)),
            second: Box::new(pane_tree(b, panes, dump, leaves)),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::{HOLD, SaveHold, killed_by_signal};

    #[test]
    fn a_hold_pauses_saves_until_it_runs_out() {
        let now = Instant::now();
        let mut hold = SaveHold::default();
        assert!(!hold.active(now));
        hold.start(now);
        assert!(hold.active(now));
        assert!(hold.active(now + HOLD / 2));
        assert!(!hold.active(now + HOLD));
    }

    #[test]
    fn signal_deaths_hold_saves_but_plain_exits_do_not() {
        assert!(killed_by_signal(None));
        assert!(killed_by_signal(Some(129)));
        assert!(killed_by_signal(Some(143)));
        assert!(!killed_by_signal(Some(0)));
        assert!(!killed_by_signal(Some(1)));
        assert!(!killed_by_signal(Some(130)));
    }
}
