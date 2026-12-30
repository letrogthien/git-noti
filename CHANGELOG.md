# Changelog

All notable changes to **GitNoti** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.2.1] - 2026-12-30

### Added
- Persisted `notified_keys` to local config so GitLab notifications that arrive while your machine is powered off or asleep immediately pop up on next boot without duplicating previously seen alerts.

## [0.2.0] - 2026-12-30

### Changed
- Redesigned **GitNoti** into a zero-clutter **background tray + OS Notification Center daemon**:
  - Starts silently in the system tray once at least one GitLab account is connected.
  - Closing the Settings/Accounts window hides to the system tray instead of quitting.
  - Dedicated background Tokio engine continues polling, refreshing OAuth tokens, and pushing OS notifications even while the window is hidden.
  - OS notifications on Linux now support interactive actions: click to open the direct GitLab mention link in your browser, or click **Mark Done** right on the notification.
  - System tray menu displays the latest unread notifications directly (`[project] !iid Title` — click to open in browser), plus **Sync Now**, **Mark All Done**, **Test Notification**, **Do Not Disturb**, **Settings & Accounts**, and **Quit**.
- Removed the permanent feed window UI; Settings & OAuth setup open on demand from the tray.

## [0.1.1] - 2026-12-30

### Changed
- Simplified notification cards to title-only layout and removed inline expansion and comments.

## [0.1.0] - 2026-12-30

### Added
- Initial release with domain-first GitLab OAuth 2.0 PKCE, PAT login, multi-account support, native desktop notifications, system tray, and GitHub Actions CI/Release pipelines.
