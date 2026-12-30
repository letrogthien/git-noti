<div align="center">

<img src="assets/icon.svg" width="88" height="88" alt="GitNoti icon" />

# GitNoti

**A fast, ultra-clean desktop notification client for GitLab.**  
Built in pure Rust for **Linux** and **Windows** — supports `gitlab.com` and self-hosted GitLab instances.

[![CI](https://github.com/letrogthien/git-noti/actions/workflows/ci.yml/badge.svg)](https://github.com/letrogthien/git-noti/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/letrogthien/git-noti?color=fc6d26)](https://github.com/letrogthien/git-noti/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Built%20with-Rust-orange.svg)](https://www.rust-lang.org/)

</div>

---

## Why GitNoti?

GitLab's web UI buries mentions, assignments, and review requests behind browser tabs and noisy emails. **GitNoti** stays quietly in your system tray, delivers crisp desktop alerts with **clear project context**, and shows a calm, scannable **title-only notification feed** — click any title to jump straight to the exact GitLab issue, MR, or `#note_xxxx` mention in your browser.

## Features

- **Domain-First GitLab OAuth 2.0 (PKCE)** — Enter any GitLab domain (`gitlab.com` or `git.yourcompany.com`) before authenticating via a local loopback callback (`127.0.0.1:42819/callback`) with automatic token refresh. Personal Access Token (PAT) login is also supported.
- **Multi-Account & Multi-Instance** — Monitor personal `gitlab.com` and self-hosted company GitLab accounts side by side.
- **Project-First Clarity** — Every notification card and OS toast displays a deterministic color-coded **project badge** (`group/project`), target reference (`#412`, `!865`), and reason pill (`Assigned`, `Mentioned`, `Direct @`, `Review`, `Pipeline`, `Conflict`).
- **Title-Only, Zero Clutter** — Compact, high-signal notification cards showing only what matters: project, reason, title, author, and time.
- **Direct Mention Links** — Click any title (or press `Enter` / `o`) to open GitLab straight to the exact `#note_xxxx` mention anchor, or copy the link in one click.
- **Ergonomic Triage** — Filter by category (`All`, `Assigned`, `Mentions`, `Reviews`, `Pinned`) or **Project**, instant fuzzy search (`/`), **Pin**, **Snooze** (`15m`, `1h`, `3h`, `Tomorrow`), **Mark Done**, and **Mark All Done**.
- **Native System Tray & OS Notifications** — Native Linux StatusNotifierItem (Wayland/X11, no GTK conflict) and Windows Tray icon, plus native desktop alerts with **Do Not Disturb** toggle.
- **Obsidian Dark & Porcelain Light Themes** — Carefully tuned contrast, spacing, and typography.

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

Prefer not to create an OAuth app? Switch to the **Personal Access Token** tab and create a token with `api` and `read_user` scopes in one click.

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `j` / `k` or `↑` / `↓` | Navigate notifications |
| `Enter` or `o` | Open direct mention link in browser |
| `d` | Mark selected notification as done |
| `p` | Pin / unpin selected notification |
| `/` | Focus search bar |
| `Ctrl + R` | Sync notifications now |
| `Esc` | Clear search / deselect |

## Project Structure

```text
src/
├── main.rs            # Entry point, window viewport & embedded vector-rendered icon
├── app.rs             # Application state, Tokio async bridge, polling & keyboard shortcuts
├── config.rs          # Persistent configuration (accounts, polling, theme, DND, pins, snoozes)
├── storage.rs         # Atomic local config persistence (0600 permissions on Unix)
├── models.rs          # GitLab domain models & domain normalizer
├── notify.rs          # Cross-platform native desktop notifications (Linux D-Bus / Windows Toast)
├── tray.rs            # Cross-platform system tray (Linux ksni / Windows tray-icon)
├── gitlab/
│   ├── auth.rs        # Domain-first OAuth 2.0 PKCE loopback server, token refresh & PAT auth
│   ├── client.rs      # Async GitLab API v4 client (todos, mark done, current user)
│   └── error.rs       # Typed GitLab API & OAuth errors
└── ui/
    ├── theme.rs       # Obsidian Dark & Porcelain Light palettes + deterministic project badges
    ├── auth_view.rs   # Domain-first OAuth & PAT onboarding view
    ├── header.rs      # Top bar, search, filter tabs, project filter & sort controls
    ├── list.rs        # Compact title-only notification feed with quick triage actions
    └── settings.rs    # Accounts, polling, DND, theme & shortcuts settings
```

## Contributing

Contributions are welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) before opening a pull request.

## Security

Please review [SECURITY.md](SECURITY.md) for how tokens are handled and how to report vulnerabilities.

## License

Licensed under the [MIT License](LICENSE).
