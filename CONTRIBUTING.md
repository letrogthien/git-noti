# Contributing to GitNoti

Thank you for your interest in improving **GitNoti**!

## Guiding Principles

GitNoti is intentionally a **focused, lightweight notification client** — not a full GitLab web clone. Every feature should keep the UI calm, scannable, fast, and ergonomic.

## Development Workflow

1. Fork the repository and create a descriptive branch (`feat/...` or `fix/...`).
2. Run locally without heavy release builds:
   ```bash
   cargo run
   ```
3. Before opening a Pull Request, ensure all checks pass:
   ```bash
   cargo fmt --all -- --check
   cargo clippy --all-targets -- -D warnings
   cargo test
   ```
4. Keep commits clear and focused (Conventional Commits recommended: `feat:`, `fix:`, `docs:`, `refactor:`, `chore:`).

## Reporting Bugs

Please use the GitHub Issue templates and include your OS (Linux Wayland/X11 or Windows), GitNoti version, and whether you are using `gitlab.com` or self-hosted GitLab.
