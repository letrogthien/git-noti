<div align="center">

<img src="assets/icon.svg" width="88" height="88" alt="GitNoti icon" />

# GitNoti

**Zero-clutter background GitLab notification daemon for Linux & Windows.**  
Built in pure Rust — delivers GitLab notifications directly to your **OS Notification Center** and **System Tray** (`gitlab.com` & self-hosted).

[![CI](https://github.com/letrogthien/git-noti/actions/workflows/ci.yml/badge.svg)](https://github.com/letrogthien/git-noti/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/letrogthien/git-noti?color=fc6d26)](https://github.com/letrogthien/git-noti/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange.svg)](https://www.rust-lang.org/)

</div>

---

## How GitNoti Works

**GitNoti** has **no permanent window cluttering your desktop**:

1. **First Launch**: Opens a compact setup window so you can enter your GitLab domain (`gitlab.com` or self-hosted) and connect via **OAuth 2.0 (PKCE)** or **Personal Access Token**.
2. **Background Tray Daemon**: Once connected, GitNoti starts silently in your **System Tray** (and closing the Settings window hides it to the tray instead of quitting).
3. **OS Notification Center as the UI**: Whenever you're assigned, mentioned, or requested for review, GitNoti pushes a native OS notification showing `[group/project] Reason · !iid` + `Title` + `@author`:
   - **Click the OS notification** (Linux) to jump straight to the exact GitLab `#note_xxxx` mention in your browser.
   - **Click "Mark Done"** right inside the OS notification (Linux) to dismiss it on GitLab without opening any window.
4. **System Tray Quick Menu**: Right-click (or click) the tray icon to see your latest unread items (`[project] !865 Title` — 1 click opens in browser), **Sync Now**, **Mark All Done**, **Test Notification**, **Do Not Disturb**, or open **Settings & Accounts**.

## Features

- **Domain-First GitLab OAuth 2.0 (PKCE)** — Enter any GitLab domain (`gitlab.com` or `git.yourcompany.com`) before authenticating via local loopback callback (`127.0.0.1:42819/callback`) with automatic token refresh. Personal Access Token (PAT) login is also supported.
- **Multi-Account & Multi-Instance** — Monitor personal `gitlab.com` and self-hosted company GitLab accounts simultaneously.
- **Native OS Notifications & Actions** — Freedesktop D-Bus notifications on Linux (with click-to-open & **Mark Done** action button) and native Toast notifications on Windows.
- **Always-On System Tray** — Live unread count + clickable unread notification list right in the Linux StatusNotifierItem (`ksni`) tray menu and native Windows tray (`tray-icon`).
- **Silent Background Startup** — Starts hidden in the tray once an account is connected; closing the Settings window hides back to tray.
- **Configurable Polling & Do Not Disturb** — Choose `15s`, `30s`, `1m`, `2m`, or `5m` polling intervals, pause alerts with Do Not Disturb, and verify alerts anytime with **Test Notification**.

## Installation

### Prebuilt Binaries (Linux & Windows)

Download the latest release for your OS from [**GitHub Releases**](https://github.com/letrogthien/git-noti/releases):

- **Linux (`x86_64`)**: `git-noti-vX.Y.Z-linux-x86_64.tar.gz`
- **Windows (`x86_64`)**: `git-noti-vX.Y.Z-windows-x86_64.zip`

Verify integrity with `SHA256SUMS.txt` attached to each release.

### Run from Source (Rust)

```bash
git clone https://github.com/letrogthien/git-noti.git
cd git-noti
cargo run
```

> **Linux build dependencies** (Debian/Ubuntu):
> ```bash
> sudo apt-get install libdbus-1-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev pkg-config
> ```

## OAuth 2.0 Setup (One-Time per GitLab Domain)

1. Launch **GitNoti** and enter your GitLab domain (e.g. `gitlab.com` or `git.company.com`).
2. Click **Open GitLab Applications Settings ↗** (opens `https://<your-domain>/-/user_settings/applications`).
3. Create a new application:
   - **Name**: `GitNoti`
   - **Redirect URI**: `http://127.0.0.1:42819/callback`
   - **Confidential**: **Unchecked** (uses secure OAuth 2.0 PKCE)
   - **Scopes**: `api`, `read_user`
4. Copy the generated **Application ID**, paste it into GitNoti, and click **Continue with GitLab OAuth ↗**.

## Project Structure

```text
src/
├── main.rs            # Entry point, silent tray startup when accounts exist
├── app.rs             # Always-on Tokio background polling daemon + on-demand Settings/OAuth window
├── config.rs          # Persistent configuration (accounts, polling interval, DND, theme)
├── storage.rs         # Atomic local config persistence (0600 permissions on Unix)
├── models.rs          # GitLab domain models & domain normalizer
├── notify.rs          # Native OS notifications with interactive Linux actions (Open / Mark Done)
├── tray.rs            # Cross-platform system tray with live unread notification entries
├── gitlab/
│   ├── auth.rs        # Domain-first OAuth 2.0 PKCE loopback server, token refresh & PAT auth
│   ├── client.rs      # Async GitLab API v4 client (todos, mark done, current user)
│   └── error.rs       # Typed GitLab API & OAuth errors
└── ui/
    ├── theme.rs       # Obsidian Dark & Porcelain Light palettes
    ├── auth_view.rs   # On-demand Domain-first OAuth & PAT setup view
    └── settings.rs    # On-demand Settings, Accounts, Test Notification & Hide-to-Tray view
```

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.

## Security

Please review [SECURITY.md](SECURITY.md) for how tokens are handled and how to report vulnerabilities.

## License

Licensed under the [MIT License](LICENSE).
