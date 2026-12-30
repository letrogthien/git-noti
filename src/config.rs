use crate::models::{Account, AppTheme};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    #[serde(default)]
    pub accounts: Vec<Account>,
    /// Polling interval in seconds (default 60s)
    #[serde(default = "default_poll_interval")]
    pub poll_interval_secs: u64,
    #[serde(default)]
    pub theme: AppTheme,
    /// Enable native OS desktop notifications
    #[serde(default = "default_true")]
    pub desktop_notifications: bool,
    /// Do Not Disturb mode (pauses desktop popups while still syncing)
    #[serde(default)]
    pub do_not_disturb: bool,
    /// Remembered OAuth client IDs per domain so re-auth is 1 click
    #[serde(default)]
    pub saved_oauth_clients: HashMap<String, String>,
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
            theme: AppTheme::Dark,
            desktop_notifications: true,
            do_not_disturb: false,
            saved_oauth_clients: HashMap::new(),
        }
    }
}
