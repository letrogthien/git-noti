use thiserror::Error;

#[derive(Debug, Error)]
pub enum GitLabError {
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("Authentication expired or invalid (HTTP 401). Please reconnect this account.")]
    Unauthorized,

    #[error("Access forbidden (HTTP 403). Ensure your OAuth/PAT token has 'api' scope.")]
    Forbidden,

    #[error("Rate limited by GitLab (HTTP 429). Retrying later.")]
    RateLimited,

    #[error("GitLab API error (HTTP {status}): {message}")]
    Api { status: u16, message: String },

    #[error("OAuth error: {0}")]
    OAuth(String),

    #[error("Unsupported target type for comments: {0}")]
    UnsupportedTarget(String),
}
