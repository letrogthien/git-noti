# Changelog

All notable changes to **GitNoti** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.1] - 2026-12-30

### Changed
- Simplified notification cards to a crisp, title-only layout — click any title (or press `Enter` / `o`) to jump straight to the exact GitLab mention link in your browser.
- Removed inline content expansion and in-app comment/reply threads to keep the app ultra-lightweight and distraction-free.
- Added inline copy-link, pin, snooze, and mark-done micro-actions directly on each card.

## [0.1.0] - 2026-12-30

### Added
- Domain-first GitLab OAuth 2.0 + PKCE authentication (`gitlab.com` & self-hosted instances) with automatic token refresh and Personal Access Token fallback.
- Multi-account & multi-instance support.
- Deterministic color-coded project badges, target references (`#iid` / `!iid`), and action reason pills.
- Ergonomic triage tools: category tabs (`All`, `Assigned`, `Mentions`, `Reviews`, `Pinned`), project filter, fuzzy search, pin, snooze (`15m`, `1h`, `3h`, `Tomorrow`), mark done, and mark all done.
- Native OS desktop notifications (Linux D-Bus & Windows Toast) with Do Not Disturb mode.
- Cross-platform system tray integration (Linux StatusNotifierItem via `ksni`, Windows native tray via `tray-icon`).
- Obsidian Dark and Porcelain Light themes.
- GitHub Actions CI (`ci.yml`) and cross-platform Release pipeline (`release.yml`) for Linux and Windows.
