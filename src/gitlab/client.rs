use crate::gitlab::error::GitLabError;
use crate::models::{Account, GitLabDiscussion, GitLabNote, GitLabTodo, GitLabUser};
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

    fn target_resource_path(
        project_id: u64,
        target_type: &str,
        target_iid: u64,
    ) -> Result<String, GitLabError> {
        match target_type {
            "Issue" => Ok(format!("projects/{}/issues/{}", project_id, target_iid)),
            "MergeRequest" => Ok(format!(
                "projects/{}/merge_requests/{}",
                project_id, target_iid
            )),
            other => Err(GitLabError::UnsupportedTarget(other.to_string())),
        }
    }

    /// Fetches full threaded discussions (comments & replies) for an Issue or Merge Request.
    pub async fn list_discussions(
        &self,
        project_id: u64,
        target_type: &str,
        target_iid: u64,
    ) -> Result<Vec<GitLabDiscussion>, GitLabError> {
        let base = Self::target_resource_path(project_id, target_type, target_iid)?;
        let (k, v) = self.auth_header();
        let resp = self
            .http
            .get(self.api_url(&format!("{}/discussions", base)))
            .header(k, v)
            .query(&[("per_page", "100")])
            .send()
            .await?;
        let resp = Self::check_response(resp).await?;
        Ok(resp.json().await?)
    }

    /// Posts a new top-level comment on an Issue or Merge Request.
    pub async fn post_note(
        &self,
        project_id: u64,
        target_type: &str,
        target_iid: u64,
        body: &str,
    ) -> Result<GitLabNote, GitLabError> {
        let base = Self::target_resource_path(project_id, target_type, target_iid)?;
        let (k, v) = self.auth_header();
        let resp = self
            .http
            .post(self.api_url(&format!("{}/notes", base)))
            .header(k, v)
            .json(&serde_json::json!({ "body": body }))
            .send()
            .await?;
        let resp = Self::check_response(resp).await?;
        Ok(resp.json().await?)
    }

    /// Replies directly inside an existing discussion thread.
    pub async fn reply_to_discussion(
        &self,
        project_id: u64,
        target_type: &str,
        target_iid: u64,
        discussion_id: &str,
        body: &str,
    ) -> Result<GitLabNote, GitLabError> {
        let base = Self::target_resource_path(project_id, target_type, target_iid)?;
        let (k, v) = self.auth_header();
        let resp = self
            .http
            .post(self.api_url(&format!("{}/discussions/{}/notes", base, discussion_id)))
            .header(k, v)
            .json(&serde_json::json!({ "body": body }))
            .send()
            .await?;
        let resp = Self::check_response(resp).await?;
        Ok(resp.json().await?)
    }

    /// Fetches project members (including inherited group members) for `@mention` autocomplete.
    pub async fn list_project_members(
        &self,
        project_id: u64,
    ) -> Result<Vec<GitLabUser>, GitLabError> {
        let (k, v) = self.auth_header();
        let resp = self
            .http
            .get(self.api_url(&format!("projects/{}/members/all", project_id)))
            .header(k, v)
            .query(&[("per_page", "100")])
            .send()
            .await?;
        let resp = Self::check_response(resp).await?;
        Ok(resp.json().await?)
    }

    /// Quick-approve a Merge Request directly from a review notification.
    pub async fn approve_merge_request(
        &self,
        project_id: u64,
        mr_iid: u64,
    ) -> Result<(), GitLabError> {
        let (k, v) = self.auth_header();
        let resp = self
            .http
            .post(self.api_url(&format!(
                "projects/{}/merge_requests/{}/approve",
                project_id, mr_iid
            )))
            .header(k, v)
            .send()
            .await?;
        Self::check_response(resp).await?;
        Ok(())
    }
}
