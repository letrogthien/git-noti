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
    pub title: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitLabTodo {
    pub id: u64,
    pub project: GitLabProject,
    pub author: GitLabUser,
    pub action_name: String,
    pub target_type: String,
    pub target: GitLabTarget,
    /// Direct URL to the exact issue, MR, or `#note_123` anchor!
    pub target_url: String,
    #[serde(default)]
    pub body: String,
    pub state: String,
    pub created_at: DateTime<Utc>,
}

/// App-level notification item combining a GitLabTodo with its source Account
#[derive(Debug, Clone)]
pub struct NotificationItem {
    pub account_id: Uuid,
    #[allow(dead_code)]
    pub account_domain: String,
    pub todo: GitLabTodo,
}

impl NotificationItem {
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

    /// Concise project label (last 2 path segments) so deeply nested GitLab groups
    /// like `org/sub/team/group/repo` stay scannable in toasts and cards.
    pub fn project_short(&self) -> String {
        let full = self.project_display();
        let parts: Vec<&str> = full.split('/').filter(|s| !s.is_empty()).collect();
        if parts.len() <= 2 {
            full.to_string()
        } else {
            format!("{}/{}", parts[parts.len() - 2], parts[parts.len() - 1])
        }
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
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum AppTheme {
    #[default]
    System,
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum NotificationMode {
    #[default]
    CustomToast,
    NativeOs,
    Both,
}

/// Normalize a user-entered GitLab domain into `(base_url, display_domain)`.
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
}
