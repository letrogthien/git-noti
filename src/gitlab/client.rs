use crate::gitlab::error::GitLabError;
use crate::models::{Account, GitLabTodo, GitLabUser};
use reqwest::{header, Client, Response};

#[derive(Clone)]
pub struct GitLabClient {
    http: Client,
    base_url: String,
    token: String,
    is_oauth: bool,
}

impl GitLabClient {
    pub fn new(base_url: String, token: String, is_oauth: bool) -> Self {
        let http = Client::builder()
            .user_agent("git-noti/0.1.0")
            .timeout(std::time::Duration::from_secs(20))
            .build()
            .expect("Failed to build reqwest client");
        Self {
            http,
            base_url: base_url.trim_end_matches('/').to_string(),
            token,
            is_oauth,
        }
    }

    pub fn from_account(account: &Account) -> Self {
        Self::new(
            account.base_url.clone(),
            account.bearer_token().to_string(),
            account.is_oauth(),
        )
    }

    fn auth_header(&self) -> (header::HeaderName, String) {
        if self.is_oauth {
            (header::AUTHORIZATION, format!("Bearer {}", self.token))
        } else {
            (
                header::HeaderName::from_static("private-token"),
                self.token.clone(),
            )
        }
    }

    fn api_url(&self, path: &str) -> String {
        format!("{}/api/v4/{}", self.base_url, path.trim_start_matches('/'))
    }

    async fn check_response(resp: Response) -> Result<Response, GitLabError> {
        let status = resp.status();
        if status.is_success() {
            return Ok(resp);
        }
        match status.as_u16() {
            401 => Err(GitLabError::Unauthorized),
            403 => Err(GitLabError::Forbidden),
            429 => Err(GitLabError::RateLimited),
            code => {
                let message = resp.text().await.unwrap_or_else(|_| status.to_string());
                Err(GitLabError::Api {
                    status: code,
                    message,
                })
            }
        }
    }

    pub async fn get_current_user(&self) -> Result<GitLabUser, GitLabError> {
        let (k, v) = self.auth_header();
        let resp = self
            .http
            .get(self.api_url("user"))
            .header(k, v)
            .send()
            .await?;
        let resp = Self::check_response(resp).await?;
        Ok(resp.json().await?)
    }

    /// Fetches pending GitLab To-Do notifications (mentions, assignments, review requests, etc.)
    pub async fn list_pending_todos(&self) -> Result<Vec<GitLabTodo>, GitLabError> {
        let (k, v) = self.auth_header();
        let resp = self
            .http
            .get(self.api_url("todos"))
            .header(k, v)
            .query(&[("state", "pending"), ("per_page", "100")])
            .send()
            .await?;
        let resp = Self::check_response(resp).await?;
        Ok(resp.json().await?)
    }

    pub async fn mark_todo_done(&self, todo_id: u64) -> Result<(), GitLabError> {
        let (k, v) = self.auth_header();
        let resp = self
            .http
            .post(self.api_url(&format!("todos/{}/mark_as_done", todo_id)))
            .header(k, v)
            .send()
            .await?;
        Self::check_response(resp).await?;
        Ok(())
    }

    pub async fn mark_all_todos_done(&self) -> Result<(), GitLabError> {
        let (k, v) = self.auth_header();
        let resp = self
            .http
            .post(self.api_url("todos/mark_as_done"))
            .header(k, v)
            .send()
            .await?;
        Self::check_response(resp).await?;
        Ok(())
    }
}
