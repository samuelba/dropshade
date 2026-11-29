//! Starting Dropshade at log-in through the GNOME Shell extension, which owns that setting there.

use iced::Task;
use zbus::Connection;

use super::SettingsMessage;
use crate::app::{App, Message};
use crate::ipc::client;

impl App {
    /// Asks the extension whether it starts Dropshade; an older one cannot, and the panel then
    /// leaves the switch out.
    pub(super) fn read_shell_login_start(&self) -> Task<Message> {
        let connection = self.ipc.clone();
        Task::perform(
            async move { client::shell_start_hidden(&session(connection).await?).await },
            |result| {
                let on = result
                    .inspect_err(
                        |error| tracing::debug!(%error, "no log-in start in the extension"),
                    )
                    .ok();
                Message::Settings(SettingsMessage::ShellLoginStart(on))
            },
        )
    }

    pub(super) fn write_shell_login_start(&self, on: bool) -> Task<Message> {
        let connection = self.ipc.clone();
        Task::perform(
            async move { client::set_shell_start_hidden(&session(connection).await?, on).await },
            move |result| {
                Message::Settings(match result {
                    Ok(()) => SettingsMessage::ShellLoginStart(Some(on)),
                    Err(error) => SettingsMessage::ShellLoginStartFailed(format!(
                        "Could not change the start at log-in: {error}"
                    )),
                })
            },
        )
    }
}

async fn session(connection: Option<Connection>) -> zbus::Result<Connection> {
    match connection {
        Some(connection) => Ok(connection),
        None => Connection::session().await,
    }
}
