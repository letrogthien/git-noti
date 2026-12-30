use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum AuthMethod {
    OAuth {
        client_id: String,
        #[serde(default)]
        client_secret: Option<String>,
        access_token: String,
        refresh_token: Option<String>,
        expires_at: Option<DateTime<Utc>>,
    },
    PersonalAccessToken {
        token: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Account {
    pub id: Uuid,
    /// Normalized base URL, e.g. "https://gitlab.com" or "https://git.company.com"
    pub base_url: String,
    /// Human-friendly domain display, e.g. "gitlab.com"
    pub domain: String,
    pub user_id: u64,
    pub username: String,
    pub display_name: String,
    pub avatar_url: Option<String>,
    pub auth: AuthMethod,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

impl Account {
    pub fn bearer_token(&self) -> &str {
        match &self.auth {
            AuthMethod::OAuth { access_token, .. } => access_token,
            AuthMethod::PersonalAccessToken { token } => token,
        }
    }

    pub fn is_oauth(&self) -> bool {
        matches!(self.auth, AuthMethod::OAuth { .. })
    }

    pub fn needs_token_refresh(&self) -> bool {
        match &self.auth {
            AuthMethod::OAuth {
                refresh_token: Some(_),
                expires_at: Some(exp),
                ..
            } => Utc::now() + chrono::Duration::minutes(2) >= *exp,
            _ => false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitLabUser {
    pub id: u64,
    pub username: String,
    pub name: String,
    #[serde(default)]
    pub avatar_url: Option<String>,
    #[serde(default)]
    pub web_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitLabProject {
    pub id: u64,
    pub name: String,
    #[serde(default)]
    pub name_with_namespace: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub path_with_namespace: String,
}

impl GitLabProject {
    pub fn display_path(&self) -> &str {
        if !self.path_with_namespace.is_empty() {
            &self.path_with_namespace
        } else if !self.name_with_namespace.is_empty() {
            &self.name_with_namespace
        } else {
            &self.name
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitLabTarget {
    #[serde(default)]
    pub id: u64,
    #[serde(default)]
    pub iid: u64,
    #[serde(default)]
    pub project_id: Option<u64>,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub state: Option<String>,
    #[serde(default)]
    pub web_url: Option<String>,
    #[serde(default)]
    pub labels: Vec<String>,
    #[serde(default)]
    pub source_branch: Option<String>,
    #[serde(default)]
    pub target_branch: Option<String>,
    #[serde(default)]
    pub draft: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitLabTodo {
    pub id: u64,
    pub project: GitLabProject,
    pub author: GitLabUser,
    /// e.g. "assigned", "mentioned", "directly_addressed", "review_requested",
    /// "build_failed", "marked", "approval_required", "unmergeable", "merge_train_removed"
    pub action_name: String,
    /// "Issue", "MergeRequest", "Epic", "DesignManagement::Design", etc.
    pub target_type: String,
    pub target: GitLabTarget,
    /// Direct URL to the exact issue, MR, or `#note_123` anchor!
    pub target_url: String,
    #[serde(default)]
    pub body: String,
    /// "pending" or "done"
    pub state: String,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
}

/// App-level notification item combining a GitLabTodo with its source Account
#[derive(Debug, Clone)]
pub struct NotificationItem {
    pub account_id: Uuid,
    pub account_domain: String,
    pub todo: GitLabTodo,
}

impl NotificationItem {
    /// Unique composite key across multiple GitLab accounts/instances
    pub fn key(&self) -> String {
        format!("{}:{}", self.account_id, self.todo.id)
    }

    pub fn reason(&self) -> NotificationReason {
        NotificationReason::from_action(&self.todo.action_name)
    }

    pub fn target_ref(&self) -> String {
        let prefix = match self.todo.target_type.as_str() {
            "MergeRequest" => "!",
            "Issue" => "#",
            "Epic" => "&",
            _ => "#",
        };
        if self.todo.target.iid > 0 {
            format!("{}{}", prefix, self.todo.target.iid)
        } else {
            self.todo.target_type.clone()
        }
    }

    pub fn title(&self) -> &str {
        if !self.todo.target.title.is_empty() {
            &self.todo.target.title
        } else if !self.todo.body.is_empty() {
            &self.todo.body
        } else {
            "(Untitled)"
        }
    }

    pub fn project_display(&self) -> &str {
        self.todo.project.display_path()
    }

    pub fn target_note_id(&self) -> Option<u64> {
        // GitLab target_url often ends with `#note_123456`
        let fragment = self.todo.target_url.split('#').nth(1)?;
        let num = fragment.strip_prefix("note_")?;
        num.parse::<u64>().ok()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationReason {
    Assigned,
    Mentioned,
    DirectlyAddressed,
    ReviewRequested,
    BuildFailed,
    ApprovalRequired,
    Marked,
    Unmergeable,
    Other,
}

impl NotificationReason {
    pub fn from_action(action: &str) -> Self {
        match action {
            "assigned" => Self::Assigned,
            "mentioned" => Self::Mentioned,
            "directly_addressed" => Self::DirectlyAddressed,
            "review_requested" => Self::ReviewRequested,
            "build_failed" => Self::BuildFailed,
            "approval_required" => Self::ApprovalRequired,
            "marked" => Self::Marked,
            "unmergeable" | "merge_train_removed" => Self::Unmergeable,
            _ => Self::Other,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Assigned => "Assigned",
            Self::Mentioned => "Mentioned",
            Self::DirectlyAddressed => "Direct @",
            Self::ReviewRequested => "Review",
            Self::BuildFailed => "Pipeline",
            Self::ApprovalRequired => "Approval",
            Self::Marked => "Marked",
            Self::Unmergeable => "Conflict",
            Self::Other => "Update",
        }
    }

    pub fn is_mention(&self) -> bool {
        matches!(self, Self::Mentioned | Self::DirectlyAddressed)
    }

    pub fn is_review(&self) -> bool {
        matches!(self, Self::ReviewRequested | Self::ApprovalRequired)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitLabNote {
    pub id: u64,
    pub body: String,
    pub author: GitLabUser,
    pub created_at: DateTime<Utc>,
    #[serde(default)]
    pub updated_at: Option<DateTime<Utc>>,
    #[serde(default)]
    pub system: bool,
    #[serde(default)]
    pub resolvable: bool,
    #[serde(default)]
    pub resolved: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitLabDiscussion {
    pub id: String,
    #[serde(default)]
    pub individual_note: bool,
    #[serde(default)]
    pub notes: Vec<GitLabNote>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum FilterTab {
    #[default]
    All,
    Assigned,
    Mentioned,
    Review,
    Pinned,
}

impl FilterTab {
    pub fn label(&self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Assigned => "Assigned",
            Self::Mentioned => "Mentions",
            Self::Review => "Reviews",
            Self::Pinned => "Pinned",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SortOrder {
    #[default]
    NewestFirst,
    OldestFirst,
    ByProject,
}

impl SortOrder {
    pub fn label(&self) -> &'static str {
        match self {
            Self::NewestFirst => "Newest",
            Self::OldestFirst => "Oldest",
            Self::ByProject => "Project",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AppTheme {
    #[default]
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnoozeDuration {
    FifteenMinutes,
    OneHour,
    ThreeHours,
    UntilTomorrow,
}

impl SnoozeDuration {
    pub fn label(&self) -> &'static str {
        match self {
            Self::FifteenMinutes => "15 min",
            Self::OneHour => "1 hour",
            Self::ThreeHours => "3 hours",
            Self::UntilTomorrow => "Tomorrow",
        }
    }

    pub fn until(&self) -> DateTime<Utc> {
        let now = Utc::now();
        match self {
            Self::FifteenMinutes => now + chrono::Duration::minutes(15),
            Self::OneHour => now + chrono::Duration::hours(1),
            Self::ThreeHours => now + chrono::Duration::hours(3),
            Self::UntilTomorrow => now + chrono::Duration::hours(24),
        }
    }
}

/// Formats a timestamp into a compact, scannable relative time string (e.g. "now", "4m", "2h", "3d")
pub fn format_relative_time(dt: DateTime<Utc>) -> String {
    let diff = Utc::now().signed_duration_since(dt);
    let secs = diff.num_seconds();
    if secs < 45 {
        "now".to_string()
    } else if secs < 3600 {
        format!("{}m", secs / 60)
    } else if secs < 86_400 {
        format!("{}h", secs / 3600)
    } else if secs < 86_400 * 30 {
        format!("{}d", secs / 86_400)
    } else {
        dt.format("%b %d").to_string()
    }
}

/// Extract active `@mention` query at the end of the text (or before cursor) for autocomplete.
/// Returns `Some((start_byte_index, query_without_at))` when user is typing `@...`.
pub fn active_mention_query(text: &str) -> Option<(usize, &str)> {
    let trimmed_end = text;
    let at_pos = trimmed_end.rfind('@')?;
    // Ensure '@' is at start of string or preceded by whitespace / punctuation
    if at_pos > 0 {
        let prev = trimmed_end[..at_pos].chars().next_back()?;
        if prev.is_alphanumeric() || prev == '_' || prev == '.' {
            return None;
        }
    }
    let after = &trimmed_end[at_pos + 1..];
    // No whitespace allowed inside a username query
    if after.chars().any(|c| c.is_whitespace()) {
        return None;
    }
    if after.len() > 32 {
        return None;
    }
    Some((at_pos, after))
}

/// Normalize a user-entered GitLab domain into `(base_url, display_domain)`.
/// Examples:
/// - `gitlab.com` -> `("https://gitlab.com", "gitlab.com")`
/// - `https://git.company.com/` -> `("https://git.company.com", "git.company.com")`
/// - `http://localhost:8080` -> `("http://localhost:8080", "localhost:8080")`
pub fn normalize_gitlab_domain(input: &str) -> Result<(String, String), String> {
    let trimmed = input.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err("Please enter your GitLab domain (e.g. gitlab.com)".to_string());
    }
    let with_scheme = if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        trimmed.to_string()
    } else {
        format!("https://{}", trimmed)
    };
    let parsed = url::Url::parse(&with_scheme)
        .map_err(|e| format!("Invalid GitLab domain '{}': {}", input, e))?;
    let host = parsed
        .host_str()
        .ok_or_else(|| "Domain must include a valid hostname".to_string())?;
    let domain = match parsed.port() {
        Some(port) => format!("{}:{}", host, port),
        None => host.to_string(),
    };
    let base_url = format!(
        "{}://{}{}",
        parsed.scheme(),
        domain,
        parsed.path().trim_end_matches('/')
    );
    Ok((base_url, domain))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_domain() {
        assert_eq!(
            normalize_gitlab_domain("gitlab.com").unwrap(),
            ("https://gitlab.com".to_string(), "gitlab.com".to_string())
        );
        assert_eq!(
            normalize_gitlab_domain("https://git.internal.co/").unwrap(),
            (
                "https://git.internal.co".to_string(),
                "git.internal.co".to_string()
            )
        );
        assert_eq!(
            normalize_gitlab_domain("http://localhost:8929/").unwrap(),
            (
                "http://localhost:8929".to_string(),
                "localhost:8929".to_string()
            )
        );
        assert!(normalize_gitlab_domain("   ").is_err());
    }

    #[test]
    fn test_active_mention_query() {
        assert_eq!(active_mention_query("hello @ali"), Some((6, "ali")));
        assert_eq!(active_mention_query("@"), Some((0, "")));
        assert_eq!(active_mention_query("email@domain.com"), None);
        assert_eq!(active_mention_query("hello @alice done"), None);
        assert_eq!(active_mention_query("cc (@bob"), Some((4, "bob")));
    }
}
