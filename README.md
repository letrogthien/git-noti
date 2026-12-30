<div align="center">

<img src="assets/icon.svg" width="88" height="88" alt="GitNoti icon" />

# GitNoti

**Zero-clutter background GitLab notification daemon for Linux & Windows.**  
Built with **Tauri v2 (Rust)** + **React** + **Tailwind CSS** + **shadcn/ui** — delivers GitLab notifications directly to your **OS Notification Center** and **System Tray** (`gitlab.com` & self-hosted).

[![CI](https://github.com/letrogthien/git-noti/actions/workflows/ci.yml/badge.svg)](https://github.com/letrogthien/git-noti/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/letrogthien/git-noti?color=fc6d26)](https://github.com/letrogthien/git-noti/releases)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![Rust + React](https://img.shields.io/badge/Tauri%20v2-Rust%20%2B%20React%20%2B%20shadcn%2Fui-orange.svg)](https://v2.tauri.app/)

</div>

---

## How GitNoti Works

**GitNoti** stays out of your way with **no permanent desktop window**:

1. **First Launch**: Opens a crisp **shadcn/ui** onboarding window so you can enter your GitLab domain (`gitlab.com` or self-hosted) and connect via **OAuth 2.0 (PKCE)** or **Personal Access Token**.
2. **Silent Background Daemon**: Once an account is connected, GitNoti starts hidden in your **System Tray** (and closing the Settings window hides it to the tray instead of quitting).
3. **OS Notification Center First**: New assignments, mentions, and review requests are pushed directly to your native OS Notification Center with `[group/project] Reason · !iid` + `Title` + `@author`:
   - **Click the OS notification** (Linux) to open the exact GitLab `#note_xxxx` mention link in your browser.
   - **Click "Mark Done"** right on the notification (Linux) to dismiss it on GitLab.
   - **Offline Catch-Up**: Persisted `notified_keys` ensures notifications arriving while your PC was off immediately pop up on next boot without duplicating old alerts.
4. **System Tray Quick Menu**: View your latest unread items right from the tray (`[project] !865 Title` — 1 click opens in browser), **Sync Now**, **Mark All Done**, **Test Notification**, **Do Not Disturb**, or open **Settings & Accounts**.

## Installation

### Prebuilt Installers (Linux & Windows)

Download the latest installer from [**GitHub Releases**](https://github.com/letrogthien/git-noti/releases):

- **Linux**: `.deb` / `.AppImage` / `.rpm`
- **Windows**: `.msi` / `.exe` (NSIS installer)

### Run in Development

```bash
git clone https://github.com/letrogthien/git-noti.git
cd git-noti
npm install
npm run tauri dev
```

> **Linux system libraries** (Debian/Ubuntu):
> ```bash
> sudo apt-get install libwebkit2gtk-4.1-dev libappindicator3-dev librsvg2-dev patchelf libdbus-1-dev pkg-config
> ```

## OAuth 2.0 Setup (One-Time per GitLab Domain)

1. Launch **GitNoti** and enter your GitLab domain (`gitlab.com` or `git.company.com`).
2. Click **Open GitLab Settings** (`https://<your-domain>/-/user_settings/applications`).
3. Create an application:
   - **Name**: `GitNoti`
   - **Redirect URI**: `http://127.0.0.1:42819/callback`
   - **Confidential**: **Unchecked** (OAuth 2.0 PKCE)
   - **Scopes**: `api`, `read_user`
4. Paste the **Application ID** into GitNoti and click **Continue with GitLab OAuth**.

## Project Structure

```text
├── src/                         # React + TypeScript + Tailwind CSS + shadcn/ui
│   ├── components/
│   │   ├── ui/                  # shadcn/ui primitives (Button, Card, Input, Badge, Switch, Tabs, Separator)
│   │   ├── AuthView.tsx         # Domain-first OAuth 2.0 PKCE & PAT setup
│   │   └── SettingsView.tsx     # Accounts, polling, DND, Test Notification, Hide-to-Tray
│   └── lib/tauri.ts             # Typed Tauri v2 invoke & event wrappers
└── src-tauri/                   # Pure Rust Tauri v2 Backend
    ├── tauri.conf.json
    └── src/
        ├── lib.rs               # Native System Tray, Close-to-Tray, Tokio background polling daemon & IPC
        ├── config.rs            # Persistent config & notified_keys (offline catch-up)
        ├── storage.rs           # Atomic config persistence (0600 on Unix)
        ├── models.rs            # GitLab domain models & domain normalizer
        ├── notify.rs            # Native OS notifications (Linux interactive actions / Windows Toast)
        └── gitlab/              # OAuth 2.0 PKCE loopback server, token refresh & GitLab API v4 client
```

## Contributing & Security

See [CONTRIBUTING.md](CONTRIBUTING.md) and [SECURITY.md](SECURITY.md). Licensed under the [MIT License](LICENSE).
