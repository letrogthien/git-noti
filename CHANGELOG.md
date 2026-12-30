# Changelog

All notable changes to **GitNoti** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.4.8] - 2026-12-30

### Added
- **Built-in Auto-Updater** (`tauri-plugin-updater`) backed by signed GitHub Releases (`latest.json`):
  - Silent background check on startup (and every 6 hours) with an inline **Update & Restart** banner when a new version is published.
  - Manual **Check updates** button in **Accounts & Settings** footer with live download percentage progress.
  - Automatic passive installation & restart on Windows (`.msi`/`.exe`) and Linux (`.AppImage`).

## [0.4.7] - 2026-12-30

### Added
- **Launch at login** (OS autostart) toggle in **Accounts & Settings** for both **Linux** (`~/.config/autostart/git-noti.desktop`) and **Windows** (`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`), synced with the actual OS state on startup.

## [0.4.6] - 2026-12-30

### Fixed
- Registered `io.gitnoti.desktop` AUMID on Windows native notifications so Windows displays **GitNoti** instead of **Windows PowerShell**.
- Shortened deeply nested GitLab project paths (`org/sub/team/group/repo` → `group/repo`) across notifications and inbox cards for cleaner readability.

## [0.4.5] - 2026-12-30

### Fixed
- Polished the **Custom Floating Toast** on **Windows (WebView2)**:
  - Forced true transparent WebView2 background (`Color(0, 0, 0, 0)`) so rounded corners never show an opaque box behind the card.
  - Added generous shadow padding (`p-4`) and crisp solid surface styling (removed murky `backdrop-blur` & clipped `shadow-2xl`), plus a subtle 3px GitLab Ember left accent bar.
  - Anchored Windows toast popups cleanly at the **bottom-right corner** right above the Windows taskbar (keeping top-right on Linux).

## [0.4.4] - 2026-12-30

### Fixed
- Re-snapped the **GitNoti** popover to the top-right corner beneath the System Tray 60ms after window map so GNOME Mutter never re-centers it.
- Enabled direct left-click tray toggle on Windows (`show_menu_on_left_click(false)`).

## [0.4.3] - 2026-12-30

### Changed
- Enabled true `rounded-2xl` transparent window shell with drop shadow on the main tray popover (`420×580` inner card) so it matches the Linear/Raycast design pixel-for-pixel.
- Added `· Connected` / `· Paused` live status indicators on account cards.

## [0.4.2] - 2026-12-30

### Changed
- Anchored the **GitNoti Popover** window directly beneath the System Tray (top-right on Linux, bottom-right on Windows) with `skipTaskbar: true`, `alwaysOnTop: true`, and `Esc` to dismiss back to tray.
- Streamlined the System Tray menu with `Open GitNoti` right at the top.

## [0.4.1] - 2026-12-30

### Fixed
- Snapped Custom Floating Toast strictly to the **top-right corner** on Linux Wayland (Ubuntu GNOME) by enabling XWayland positioning (`GDK_BACKEND=x11`), re-applying position after show, and dynamically resizing the toast overlay to match the exact stack height.

## [0.4.0] - 2026-12-30

### Added
- **4 Dynamic HiDPI System Tray Icons**: automatically switches between Idle (minimalist bell), Unread (bell with GitLab Ember `#FC6D26` dot), Do Not Disturb (dimmed crossed bell), and Sync Error (amber badge).
- **Custom Floating Toast Popup**: always-on-top, non-focus-stealing, transparent shadcn/ui toast overlay with 6.5s auto-dismiss progress bar (pauses on hover), 1-click **Open**, and **Done** actions. Choose between `Custom`, `OS`, or `Both` in Settings.
- **Frameless Linear/Raycast-Style Popover UI**: custom draggable header, live **Inbox** quick-glance tab + refined **Accounts & Settings** tab.
- **System Theme (Auto)**: automatically follows your OS Dark/Light color scheme in real time (`Auto | Dark | Light`).

## [0.3.0] - 2026-12-30

### Changed
- Upgraded Desktop UI to **Tauri v2 (Rust backend) + React 19 + TypeScript + Tailwind CSS + shadcn/ui** (`new-york` style, Lucide icons, Obsidian Dark & Porcelain Light themes).
- Unified cross-platform System Tray with Tauri v2's native tray API (live unread items, Sync Now, Mark All Done, Test Notification, Do Not Disturb, Settings & Accounts, Quit).
- Updated GitHub Actions CI & Release workflows to build native Linux (`.deb` / `.AppImage`) and Windows (`.msi` / `.exe`) installers via `tauri-action`.

## [0.2.1] - 2026-12-30

### Added
- Persisted `notified_keys` to local config so GitLab notifications arriving while your PC is powered off pop up immediately on next boot.

## [0.2.0] - 2026-12-30

### Changed
- Moved notifications to the OS Notification Center and System Tray background daemon.

## [0.1.0] - 2026-12-30

### Added
- Initial release with domain-first GitLab OAuth 2.0 PKCE, PAT login, multi-account support, native desktop notifications, system tray, and CI/Release pipelines.
