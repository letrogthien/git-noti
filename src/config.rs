use crate::models::{Account, AppTheme, SortOrder};
use chrono::{DateTime, Utc};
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
    #[serde(default)]
    pub sort_order: SortOrder,
    /// Enable native OS desktop notifications
    #[serde(default = "default_true")]
    pub desktop_notifications: bool,
    /// Do Not Disturb mode (pauses desktop popups while still syncing)
    #[serde(default)]
    pub do_not_disturb: bool,
    /// Show system notes (e.g. "assigned to @x", "added label") inside expanded threads
    #[serde(default)]
    pub show_system_notes: bool,
    /// Pinned notification keys ("account_id:todo_id")
    #[serde(default)]
    pub pinned_keys: HashSet<String>,
    /// Snoozed notification keys -> wake up time
    #[serde(default)]
    pub snoozed_until: HashMap<String, DateTime<Utc>>,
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
            sort_order: SortOrder::NewestFirst,
            desktop_notifications: true,
            do_not_disturb: false,
            show_system_notes: false,
            pinned_keys: HashSet::new(),
            snoozed_until: HashMap::new(),
            saved_oauth_clients: HashMap::new(),
        }
    }
}

impl AppConfig {
    pub fn prune_expired_snoozes(&mut self) -> bool {
        let now = Utc::now();
        let before = self.snoozed_until.len();
        self.snoozed_until.retain(|_, until| *until > now);
        self.snoozed_until.len() != before
    }

    pub fn is_snoozed(&self, key: &str) -> bool {
        self.snoozed_until
            .get(key)
            .map(|until| *until > Utc::now())
            .unwrap_or(false)
    }

    pub fn is_pinned(&self, key: &str) -> bool {
        self.pinned_keys.contains(key)
    }
}
