use crate::models::NotificationItem;
use notify_rust::{Notification, Timeout};
use tokio::sync::mpsc::UnboundedSender;
use uuid::Uuid;

#[cfg(target_os = "windows")]
const WINDOWS_APP_ID: &str = "io.gitnoti.desktop";

#[derive(Debug, Clone)]
pub enum NotiAction {
    MarkDone { account_id: Uuid, todo_id: u64 },
}

/// Sends a native OS desktop notification (freedesktop D-Bus on Linux, Toast on Windows).
/// Uses concise `group/repo` naming and registers `io.gitnoti.desktop` on Windows so
/// alerts show as **GitNoti** instead of Windows PowerShell.
pub fn send_desktop_notification(item: &NotificationItem, action_tx: UnboundedSender<NotiAction>) {
    let summary = format!(
        "{} · {} {}",
        item.project_short(),
        item.reason().label(),
        item.target_ref()
    );
    let body = format!("{}\n@{}", item.title(), item.todo.author.username);
    let url = item.todo.target_url.clone();
    let account_id = item.account_id;
    let todo_id = item.todo.id;

    std::thread::spawn(move || {
        #[cfg(target_os = "linux")]
        {
            let mut n = Notification::new();
            n.appname("GitNoti")
                .summary(&summary)
                .body(&body)
                .action("default", "Open in Browser")
                .action("open", "Open in Browser")
                .action("done", "Mark Done")
                .timeout(Timeout::Milliseconds(10_000));

            match n.show() {
                Ok(handle) => {
                    handle.wait_for_action(|action| match action {
                        "default" | "open" => {
                            let _ = open::that(&url);
                        }
                        "done" => {
                            let _ = action_tx.send(NotiAction::MarkDone {
                                account_id,
                                todo_id,
                            });
                        }
                        _ => {}
                    });
                }
                Err(e) => tracing::debug!("Desktop notification failed: {}", e),
            }
        }

        #[cfg(not(target_os = "linux"))]
        {
            let _ = (&url, &action_tx, account_id, todo_id);
            let mut n = Notification::new();
            n.appname("GitNoti")
                .summary(&summary)
                .body(&body)
                .timeout(Timeout::Milliseconds(8000));
            #[cfg(target_os = "windows")]
            n.app_id(WINDOWS_APP_ID);

            if let Err(e) = n.show() {
                tracing::debug!("Desktop notification failed: {}", e);
            }
        }
    });
}

/// Sends an immediate test desktop notification so the user can verify OS alerts.
pub fn send_test_notification() {
    std::thread::spawn(|| {
        let mut n = Notification::new();
        n.appname("GitNoti")
            .summary("gitlab/git-noti · Review !42")
            .body("GitNoti is running in the background and ready!\n@gitnoti-bot")
            .timeout(Timeout::Milliseconds(6000));
        #[cfg(target_os = "windows")]
        n.app_id(WINDOWS_APP_ID);

        if let Err(e) = n.show() {
            tracing::debug!("Test notification failed: {}", e);
        }
    });
}
