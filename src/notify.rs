use crate::models::NotificationItem;
use notify_rust::{Notification, Timeout};

/// Sends a native OS desktop notification (freedesktop D-Bus on Linux, Toast on Windows).
/// Always includes the project path so the user immediately knows which project triggered it.
pub fn send_desktop_notification(item: &NotificationItem) {
    let summary = format!(
        "[{}] {} · {}",
        item.project_display(),
        item.reason().label(),
        item.target_ref()
    );
    let body = format!("{}\nby @{}", item.title(), item.todo.author.username);

    // Fire-and-forget on a detached thread so D-Bus/WinRT never blocks the UI thread.
    std::thread::spawn(move || {
        let mut n = Notification::new();
        n.appname("GitNoti")
            .summary(&summary)
            .body(&body)
            .timeout(Timeout::Milliseconds(6000));

        if let Err(e) = n.show() {
            tracing::debug!("Desktop notification failed: {}", e);
        }
    });
}
