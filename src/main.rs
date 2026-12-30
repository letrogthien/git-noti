#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod config;
mod gitlab;
mod models;
mod notify;
mod storage;
mod tray;
mod ui;

use app::GitNotiApp;
use storage::load_config;
use tray::generate_app_icon_rgba;

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("git_noti=info")),
        )
        .init();

    // Start silently in the background (system tray) if accounts are already configured.
    // Only open the setup window automatically on first run when no account is connected yet.
    let start_visible = load_config().accounts.is_empty();

    let icon_rgba = generate_app_icon_rgba(64);
    let viewport = egui::ViewportBuilder::default()
        .with_title("GitNoti — Settings & Accounts")
        .with_inner_size([480.0, 620.0])
        .with_min_inner_size([380.0, 480.0])
        .with_visible(start_visible)
        .with_icon(egui::IconData {
            rgba: icon_rgba,
            width: 64,
            height: 64,
        });

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "GitNoti",
        options,
        Box::new(|cc| Ok(Box::new(GitNotiApp::new(cc)))),
    )
}
