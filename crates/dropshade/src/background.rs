//! Starting Dropshade as a process of its own, for a command that must return to its caller.

use std::fs::File;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use zbus::Connection;

use crate::extension::launch_target;
use crate::ipc::client;

const TIMEOUT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(100);
const LOCK_FILE: &str = "dropshade-start.lock";

/// Starts a hidden instance and returns once it takes requests.
pub async fn start(connection: &Connection, config: Option<&Path>) -> zbus::Result<()> {
    // Held until the instance is on the bus, so commands started together share one.
    let _lock = lock();
    if client::presence(connection).await?.app {
        return Ok(());
    }
    let child = spawn(config)
        .map_err(|error| zbus::Error::Failure(format!("cannot start Dropshade: {error}")))?;
    wait_for_app(connection, Some(child)).await
}

/// Waits for the app to appear on the bus, or for `child`, the starting app, to give up.
pub async fn wait_for_app(connection: &Connection, mut child: Option<Child>) -> zbus::Result<()> {
    let deadline = tokio::time::Instant::now() + TIMEOUT;
    while tokio::time::Instant::now() < deadline {
        let exited = child
            .as_mut()
            .and_then(|child| child.try_wait().ok().flatten());
        if client::presence(connection).await?.app {
            return Ok(());
        }
        if let Some(status) = exited {
            return Err(zbus::Error::Failure(format!(
                "Dropshade quit while starting ({status}); run `dropshade` to see why"
            )));
        }
        tokio::time::sleep(POLL).await;
    }
    Err(zbus::Error::Failure(
        "Dropshade did not start in time".into(),
    ))
}

fn spawn(config: Option<&Path>) -> std::io::Result<Child> {
    let current = std::env::current_exe()?;
    let program = program(
        current,
        std::env::var_os("APPDIR").map(PathBuf::from),
        std::env::var_os("APPIMAGE").map(PathBuf::from),
    );
    let mut command = Command::new(program);
    if let Some(config) = config {
        command.arg("--config").arg(config);
    }
    command
        .arg("--hidden")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        // Ctrl+C in the caller's terminal is not meant for the app.
        .process_group(0)
        .spawn()
}

/// The `AppImage` file when `current` runs from its mount. A caller that is an `AppImage` itself
/// passes its own variables on to every program it starts.
fn program(current: PathBuf, appdir: Option<PathBuf>, appimage: Option<PathBuf>) -> PathBuf {
    let appimage = appimage.filter(|_| appdir.is_some_and(|dir| current.starts_with(dir)));
    launch_target(appimage.map(PathBuf::into_os_string), Some(current.clone())).unwrap_or(current)
}

fn lock() -> Option<File> {
    let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR")?;
    let file = File::create(Path::new(&runtime_dir).join(LOCK_FILE)).ok()?;
    file.lock().ok()?;
    Some(file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_app_image_starts_its_file_and_not_the_mounted_binary() {
        assert_eq!(
            program(
                "/tmp/.mount_drop/usr/bin/dropshade".into(),
                Some("/tmp/.mount_drop".into()),
                Some("/opt/Dropshade.AppImage".into()),
            ),
            Path::new("/opt/Dropshade.AppImage")
        );
    }

    #[test]
    fn the_callers_app_image_is_not_started() {
        assert_eq!(
            program(
                "/usr/bin/dropshade".into(),
                Some("/tmp/.mount_editor".into()),
                Some("/opt/Editor.AppImage".into()),
            ),
            Path::new("/usr/bin/dropshade")
        );
        assert_eq!(
            program("/usr/bin/dropshade".into(), None, None),
            Path::new("/usr/bin/dropshade")
        );
    }
}
