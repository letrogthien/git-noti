use crate::models::{Account, AppTheme, NotificationMode};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub accounts: Vec<Account>,
    /// Polling interval in seconds (default 60s)
    #[serde(default = "default_poll_interval")]
    pub poll_interval_secs: u64,
    #[serde(default)]
    pub theme: AppTheme,
    /// Enable desktop notification popups
    #[serde(default = "default_true")]
    pub desktop_notifications: bool,
    /// Custom floating toast vs native OS notification vs both
    #[serde(default)]
    pub notification_mode: NotificationMode,
    /// Do Not Disturb mode (pauses desktop popups while still syncing)
    #[serde(default)]
    pub do_not_disturb: bool,
    /// Start GitNoti automatically when logging into the OS
    #[serde(default)]
    pub launch_at_login: bool,
    /// Remembered OAuth client IDs per domain so re-auth is 1 click
    #[serde(default)]
    pub saved_oauth_clients: HashMap<String, String>,
    /// Persisted set of notification keys ("account_id:todo_id") already notified,
    /// so notifications arriving while the machine was powered off pop up on next boot
    /// without duplicating old alerts.
    #[serde(default)]
    pub notified_keys: HashSet<String>,
    /// Whether the very first baseline sync has been recorded (prevents flooding on first install)
    #[serde(default)]
    pub has_seeded_initial_sync: bool,
}

fn default_poll_interval() -> u64 {
    60
}

fn default_true() -> bool {
    true
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            accounts: Vec::new(),
            poll_interval_secs: default_poll_interval(),
            theme: AppTheme::System,
            desktop_notifications: true,
            notification_mode: NotificationMode::CustomToast,
            do_not_disturb: false,
            launch_at_login: false,
            saved_oauth_clients: HashMap::new(),
            notified_keys: HashSet::new(),
            has_seeded_initial_sync: false,
        }
    }
}
