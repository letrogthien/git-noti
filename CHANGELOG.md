# Changelog

All notable changes to **GitNoti** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.1.0] - 2026-12-30

### Added
- Domain-first GitLab OAuth 2.0 + PKCE authentication (`gitlab.com` & self-hosted instances) with automatic token refresh and Personal Access Token fallback.
- Multi-account & multi-instance support.
- Compact-by-default notification cards with deterministic color-coded project badges, target references (`#iid` / `!iid`), and action reason pills.
- Smooth inline expansion displaying notification excerpts, MR branch metadata, labels, and live threaded comments/discussions.
- Inline reply composer supporting top-level comments, direct thread replies, and live `@mention` autocomplete from thread participants and project members.
- Direct mention link opening (`Open in Browser ↗`) and clipboard copy.
- Ergonomic triage tools: category tabs (`All`, `Assigned`, `Mentions`, `Reviews`, `Pinned`), project filter, fuzzy search, pin, snooze (`15m`, `1h`, `3h`, `Tomorrow`), quick MR approval, mark done, and mark all done.
- Native OS desktop notifications (Linux D-Bus & Windows Toast) with Do Not Disturb mode.
- Cross-platform system tray integration (Linux StatusNotifierItem via `ksni`, Windows native tray via `tray-icon`).
- Obsidian Dark and Porcelain Light themes.
- Full keyboard navigation (`j`/`k`, `Enter`, `o`, `d`, `p`, `/`, `Ctrl+R`, `Ctrl+Enter`, `Esc`).
- GitHub Actions CI (`ci.yml`) and cross-platform Release pipeline (`release.yml`) for Linux and Windows.
