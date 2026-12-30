use crate::gitlab::client::GitLabClient;
use crate::gitlab::error::GitLabError;
use crate::models::{normalize_gitlab_domain, Account, AuthMethod};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chrono::{Duration, Utc};
use rand::RngCore;
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use url::Url;
use uuid::Uuid;

pub const OAUTH_CALLBACK_PORT: u16 = 42819;
pub const OAUTH_REDIRECT_URI: &str = "http://127.0.0.1:42819/callback";
pub const OAUTH_SCOPES: &str = "api read_user";

#[derive(Debug, Deserialize)]
struct OAuthTokenResponse {
    access_token: String,
    #[serde(default)]
    refresh_token: Option<String>,
    #[serde(default)]
    expires_in: Option<i64>,
}

fn generate_random_base64url(num_bytes: usize) -> String {
    let mut bytes = vec![0u8; num_bytes];
    rand::thread_rng().fill_bytes(&mut bytes);
    URL_SAFE_NO_PAD.encode(bytes)
}

fn pkce_challenge(verifier: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(verifier.as_bytes());
    let digest = hasher.finalize();
    URL_SAFE_NO_PAD.encode(digest)
}

/// Starts a full GitLab OAuth 2.0 + PKCE flow against a user-specified GitLab domain.
///
/// 1. Normalizes the domain (e.g. `gitlab.com` or `https://git.company.com`).
/// 2. Binds a local callback server on `127.0.0.1:42819`.
/// 3. Opens the system browser to `<base_url>/oauth/authorize`.
/// 4. Waits for GitLab's redirect with `code` + `state` (5-minute timeout).
/// 5. Exchanges the authorization code + PKCE verifier for access & refresh tokens.
/// 6. Fetches `/api/v4/user` to build a ready-to-use `Account`.
pub async fn run_oauth_pkce_flow(
    domain_input: &str,
    client_id: &str,
    client_secret: Option<&str>,
) -> Result<Account, GitLabError> {
    let (base_url, domain) = normalize_gitlab_domain(domain_input).map_err(GitLabError::OAuth)?;
    let client_id = client_id.trim();
    if client_id.is_empty() {
        return Err(GitLabError::OAuth(
            "Please enter the GitLab OAuth Application ID (Client ID).".to_string(),
        ));
    }

    let verifier = generate_random_base64url(48);
    let challenge = pkce_challenge(&verifier);
    let state = generate_random_base64url(24);

    let mut auth_url = Url::parse(&format!("{}/oauth/authorize", base_url))
        .map_err(|e| GitLabError::OAuth(format!("Invalid authorize URL: {}", e)))?;
    auth_url
        .query_pairs_mut()
        .append_pair("client_id", client_id)
        .append_pair("redirect_uri", OAUTH_REDIRECT_URI)
        .append_pair("response_type", "code")
        .append_pair("state", &state)
        .append_pair("scope", OAUTH_SCOPES)
        .append_pair("code_challenge", &challenge)
        .append_pair("code_challenge_method", "S256");

    let listener = TcpListener::bind(("127.0.0.1", OAUTH_CALLBACK_PORT))
        .await
        .map_err(|e| {
            GitLabError::OAuth(format!(
                "Could not bind OAuth callback port {}: {}",
                OAUTH_CALLBACK_PORT, e
            ))
        })?;

    open::that(auth_url.as_str())
        .map_err(|e| GitLabError::OAuth(format!("Failed to open browser: {}", e)))?;

    let code = tokio::time::timeout(
        std::time::Duration::from_secs(300),
        wait_for_oauth_callback(listener, &state),
    )
    .await
    .map_err(|_| GitLabError::OAuth("OAuth sign-in timed out after 5 minutes.".to_string()))??;

    // Exchange authorization code for tokens
    let http = reqwest::Client::builder()
        .user_agent("git-noti/0.1.0")
        .build()?;

    let mut params = vec![
        ("client_id", client_id.to_string()),
        ("code", code),
        ("grant_type", "authorization_code".to_string()),
        ("redirect_uri", OAUTH_REDIRECT_URI.to_string()),
        ("code_verifier", verifier),
    ];
    if let Some(secret) = client_secret.map(str::trim).filter(|s| !s.is_empty()) {
        params.push(("client_secret", secret.to_string()));
    }

    let resp = http
        .post(format!("{}/oauth/token", base_url))
        .form(&params)
        .send()
        .await?;

    if !resp.status().is_success() {
        let status = resp.status().as_u16();
        let text = resp.text().await.unwrap_or_default();
        return Err(GitLabError::OAuth(format!(
            "Token exchange failed (HTTP {}): {}",
            status, text
        )));
    }

    let token_resp: OAuthTokenResponse = resp.json().await?;
    let expires_at = token_resp
        .expires_in
        .map(|secs| Utc::now() + Duration::seconds(secs));

    let client = GitLabClient::new(base_url.clone(), token_resp.access_token.clone(), true);
    let user = client.get_current_user().await?;

    Ok(Account {
        id: Uuid::new_v4(),
        base_url,
        domain,
        user_id: user.id,
        username: user.username,
        display_name: user.name,
        avatar_url: user.avatar_url,
        auth: AuthMethod::OAuth {
            client_id: client_id.to_string(),
            client_secret: client_secret
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToString::to_string),
            access_token: token_resp.access_token,
            refresh_token: token_resp.refresh_token,
            expires_at,
        },
        enabled: true,
    })
}

/// Refreshes an expired OAuth access token using the stored refresh_token.
pub async fn refresh_oauth_token(account: &Account) -> Result<Account, GitLabError> {
    let AuthMethod::OAuth {
        client_id,
        client_secret,
        refresh_token: Some(refresh_token),
        ..
    } = &account.auth
    else {
        return Err(GitLabError::Unauthorized);
    };

    let http = reqwest::Client::builder()
        .user_agent("git-noti/0.1.0")
        .build()?;

    let mut params = vec![
        ("client_id", client_id.clone()),
        ("refresh_token", refresh_token.clone()),
        ("grant_type", "refresh_token".to_string()),
        ("redirect_uri", OAUTH_REDIRECT_URI.to_string()),
    ];
    if let Some(secret) = client_secret {
        params.push(("client_secret", secret.clone()));
    }

    let resp = http
        .post(format!("{}/oauth/token", account.base_url))
        .form(&params)
        .send()
        .await?;

    if !resp.status().is_success() {
        return Err(GitLabError::Unauthorized);
    }

    let token_resp: OAuthTokenResponse = resp.json().await?;
    let mut updated = account.clone();
    updated.auth = AuthMethod::OAuth {
        client_id: client_id.clone(),
        client_secret: client_secret.clone(),
        access_token: token_resp.access_token,
        refresh_token: token_resp
            .refresh_token
            .or_else(|| Some(refresh_token.clone())),
        expires_at: token_resp
            .expires_in
            .map(|secs| Utc::now() + Duration::seconds(secs)),
    };
    Ok(updated)
}

/// Authenticates using a GitLab Personal Access Token (fallback / quick setup).
pub async fn authenticate_with_pat(
    domain_input: &str,
    token: &str,
) -> Result<Account, GitLabError> {
    let (base_url, domain) = normalize_gitlab_domain(domain_input).map_err(GitLabError::OAuth)?;
    let token = token.trim();
    if token.is_empty() {
        return Err(GitLabError::OAuth(
            "Please enter your Personal Access Token.".to_string(),
        ));
    }

    let client = GitLabClient::new(base_url.clone(), token.to_string(), false);
    let user = client.get_current_user().await?;

    Ok(Account {
        id: Uuid::new_v4(),
        base_url,
        domain,
        user_id: user.id,
        username: user.username,
        display_name: user.name,
        avatar_url: user.avatar_url,
        auth: AuthMethod::PersonalAccessToken {
            token: token.to_string(),
        },
        enabled: true,
    })
}

async fn wait_for_oauth_callback(
    listener: TcpListener,
    expected_state: &str,
) -> Result<String, GitLabError> {
    loop {
        let (mut stream, _) = listener
            .accept()
            .await
            .map_err(|e| GitLabError::OAuth(format!("Callback accept error: {}", e)))?;

        let mut buf = [0u8; 4096];
        let n = stream
            .read(&mut buf)
            .await
            .map_err(|e| GitLabError::OAuth(format!("Callback read error: {}", e)))?;
        let request = String::from_utf8_lossy(&buf[..n]);
        let first_line = request.lines().next().unwrap_or("");
        let path = first_line.split_whitespace().nth(1).unwrap_or("/");

        // Ignore favicon or unrelated requests
        if !path.starts_with("/callback") {
            let _ = stream
                .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n")
                .await;
            continue;
        }

        let full_url = Url::parse(&format!("http://127.0.0.1{}", path))
            .map_err(|e| GitLabError::OAuth(format!("Malformed callback URL: {}", e)))?;

        let mut code = None;
        let mut state = None;
        let mut error = None;
        for (k, v) in full_url.query_pairs() {
            match k.as_ref() {
                "code" => code = Some(v.into_owned()),
                "state" => state = Some(v.into_owned()),
                "error_description" | "error" => error = Some(v.into_owned()),
                _ => {}
            }
        }

        if let Some(err_msg) = error {
            let html = callback_html(false, &format!("Authorization denied: {}", err_msg));
            let _ = send_html_response(&mut stream, &html).await;
            return Err(GitLabError::OAuth(err_msg));
        }

        if state.as_deref() != Some(expected_state) {
            let html = callback_html(false, "Invalid OAuth state parameter. Please try again.");
            let _ = send_html_response(&mut stream, &html).await;
            return Err(GitLabError::OAuth("OAuth state mismatch.".to_string()));
        }

        if let Some(auth_code) = code {
            let html = callback_html(
                true,
                "Signed in to GitLab successfully! You can close this tab and return to GitNoti.",
            );
            let _ = send_html_response(&mut stream, &html).await;
            return Ok(auth_code);
        }

        let html = callback_html(false, "Missing authorization code from GitLab.");
        let _ = send_html_response(&mut stream, &html).await;
        return Err(GitLabError::OAuth(
            "Missing authorization code in callback.".to_string(),
        ));
    }
}

async fn send_html_response(stream: &mut tokio::net::TcpStream, html: &str) -> std::io::Result<()> {
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        html.len(),
        html
    );
    stream.write_all(response.as_bytes()).await?;
    stream.flush().await
}

fn callback_html(success: bool, message: &str) -> String {
    let (accent, title) = if success {
        ("#A6E3A1", "Connected to GitNoti")
    } else {
        ("#F38BA8", "Authentication Failed")
    };
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="utf-8" />
  <title>{title}</title>
  <style>
    body {{
      margin: 0; min-height: 100vh; display: flex; align-items: center; justify-content: center;
      background: #11111B; color: #CDD6F4; font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
    }}
    .card {{
      background: #1E1E2E; border: 1px solid #313244; border-radius: 16px;
      padding: 36px 42px; max-width: 420px; text-align: center;
      box-shadow: 0 20px 60px rgba(0,0,0,0.45);
    }}
    .dot {{ width: 14px; height: 14px; border-radius: 999px; background: {accent}; margin: 0 auto 16px; }}
    h1 {{ font-size: 20px; margin: 0 0 10px; font-weight: 600; }}
    p {{ font-size: 14px; color: #A6ADC8; line-height: 1.5; margin: 0; }}
  </style>
</head>
<body>
  <div class="card">
    <div class="dot"></div>
    <h1>{title}</h1>
    <p>{message}</p>
  </div>
</body>
</html>"#
    )
}
