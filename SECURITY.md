# Security Policy

## Token & Credential Handling

- **OAuth 2.0 PKCE (S256)** is used by default with a random cryptographic `code_verifier`, CSRF `state` validation, and an ephemeral loopback callback listener bound strictly to `127.0.0.1`.
- Account tokens and settings are stored locally in your OS user config directory (`~/.config/git-noti/config.json` on Linux, `%APPDATA%\gitnoti\git-noti\config\config.json` on Windows).
- On Unix systems, the configuration file is written atomically with `0600` (owner read/write only) permissions.
- GitNoti communicates **only** with the GitLab domains you explicitly configure. There is no telemetry, analytics, or third-party relay server.

## Reporting a Vulnerability

If you discover a security issue, please report it privately via GitHub Security Advisories or contact the maintainer directly rather than opening a public issue.
