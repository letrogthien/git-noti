use crate::models::NotificationItem;
use notify_rust::{Notification, Timeout};
use tokio::sync::mpsc::UnboundedSender;
use uuid::Uuid;

#[derive(Debug, Clone)]
pub enum NotiAction {
    MarkDone { account_id: Uuid, todo_id: u64 },
}

/// Sends a native OS desktop notification (freedesktop D-Bus on Linux, Toast on Windows).
/// Always includes the project path, reason, ref, title, and author.
///
/// On Linux, supports interactive OS notification actions:
/// - Clicking the notification (or "Open in Browser") opens the exact GitLab mention URL.
/// - Clicking "Mark Done" marks the GitLab to-do as done directly in the background.
pub fn send_desktop_notification(item: &NotificationItem, action_tx: UnboundedSender<NotiAction>) {
    let summary = format!(
        "[{}] {} · {}",
        item.project_display(),
        item.reason().label(),
        item.target_ref()
    );
    let body = format!("{}\nby @{}", item.title(), item.todo.author.username);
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
            .summary("[demo/git-noti] Mentioned · !42")
            .body("GitNoti is running in the background and ready to notify you!\nby @git-noti")
            .timeout(Timeout::Milliseconds(6000));

        if let Err(e) = n.show() {
            tracing::debug!("Test notification failed: {}", e);
        }
    });
}
