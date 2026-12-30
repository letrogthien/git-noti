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
use tray::generate_app_icon_rgba;

fn main() -> eframe::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("git_noti=info")),
        )
        .init();

    let icon_rgba = generate_app_icon_rgba(64);
    let viewport = egui::ViewportBuilder::default()
        .with_title("GitNoti — GitLab Notifications")
        .with_inner_size([500.0, 720.0])
        .with_min_inner_size([380.0, 520.0])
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
