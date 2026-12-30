mod autostart;
mod config;
mod gitlab;
mod models;
mod notify;
mod storage;

use chrono::{DateTime, Utc};
use config::AppConfig;
use gitlab::auth::{
    authenticate_with_pat, refresh_oauth_token, run_oauth_pkce_flow, OAUTH_REDIRECT_URI,
    OAUTH_SCOPES,
};
use gitlab::client::GitLabClient;
use models::{normalize_gitlab_domain, Account, AppTheme, NotificationItem, NotificationMode};
use notify::{send_desktop_notification, send_test_notification, NotiAction};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use storage::{load_config, save_config};
use tauri::image::Image;
use tauri::menu::{CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::window::Color;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, Size, State, WindowEvent};
use tauri_plugin_updater::UpdaterExt;
use tokio::sync::mpsc::{self as tokio_mpsc, UnboundedReceiver, UnboundedSender};
use uuid::Uuid;

const TRAY_ID: &str = "gitnoti-tray";

const TRAY_ICON_IDLE: &[u8] = include_bytes!("../icons/tray-idle.png");
const TRAY_ICON_UNREAD: &[u8] = include_bytes!("../icons/tray-unread.png");
const TRAY_ICON_DND: &[u8] = include_bytes!("../icons/tray-dnd.png");
const TRAY_ICON_ERROR: &[u8] = include_bytes!("../icons/tray-error.png");

enum DaemonCommand {
    SyncNow,
    ConfigUpdated,
    MarkDone { account_id: Uuid, todo_id: u64 },
    MarkAllDone,
}

#[derive(Debug, Clone, Serialize)]
pub struct AccountSummary {
    pub id: Uuid,
    pub domain: String,
    pub base_url: String,
    pub username: String,
    pub display_name: String,
    pub is_oauth: bool,
    pub enabled: bool,
}

impl From<&Account> for AccountSummary {
    fn from(a: &Account) -> Self {
        Self {
            id: a.id,
            domain: a.domain.clone(),
            base_url: a.base_url.clone(),
            username: a.username.clone(),
            display_name: a.display_name.clone(),
            is_oauth: a.is_oauth(),
            enabled: a.enabled,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct NotificationItemDto {
    pub key: String,
    pub account_id: Uuid,
    pub todo_id: u64,
    pub project: String,
    pub reason: String,
    pub reason_code: String,
    pub target_ref: String,
    pub title: String,
    pub author: String,
    pub target_url: String,
    pub created_at: DateTime<Utc>,
    pub is_test: bool,
}

impl From<&NotificationItem> for NotificationItemDto {
    fn from(item: &NotificationItem) -> Self {
        Self {
            key: item.key(),
            account_id: item.account_id,
            todo_id: item.todo.id,
            project: item.project_short(),
            reason: item.reason().label().to_string(),
            reason_code: item.todo.action_name.clone(),
            target_ref: item.target_ref(),
            title: item.title().to_string(),
            author: item.todo.author.username.clone(),
            target_url: item.todo.target_url.clone(),
            created_at: item.todo.created_at,
            is_test: false,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct AppStateDto {
    pub accounts: Vec<AccountSummary>,
    pub notifications: Vec<NotificationItemDto>,
    pub poll_interval_secs: u64,
    pub theme: AppTheme,
    pub desktop_notifications: bool,
    pub notification_mode: NotificationMode,
    pub do_not_disturb: bool,
    pub launch_at_login: bool,
    pub saved_oauth_clients: HashMap<String, String>,
    pub unread_count: usize,
    pub last_synced_at: Option<DateTime<Utc>>,
    pub has_sync_error: bool,
    pub oauth_redirect_uri: String,
    pub oauth_scopes: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSettingsPayload {
    pub poll_interval_secs: Option<u64>,
    pub theme: Option<AppTheme>,
    pub desktop_notifications: Option<bool>,
    pub notification_mode: Option<NotificationMode>,
    pub do_not_disturb: Option<bool>,
    pub launch_at_login: Option<bool>,
}

#[derive(Default)]
struct RuntimeSnapshot {
    notifications: Vec<NotificationItemDto>,
    last_synced_at: Option<DateTime<Utc>>,
    has_sync_error: bool,
}

struct SharedState {
    config: Arc<Mutex<AppConfig>>,
    snapshot: Arc<Mutex<RuntimeSnapshot>>,
    daemon_tx: UnboundedSender<DaemonCommand>,
}

fn build_state_dto(config: &AppConfig, snap: &RuntimeSnapshot) -> AppStateDto {
    AppStateDto {
        accounts: config.accounts.iter().map(AccountSummary::from).collect(),
        notifications: snap.notifications.clone(),
        poll_interval_secs: config.poll_interval_secs,
        theme: config.theme,
        desktop_notifications: config.desktop_notifications,
        notification_mode: config.notification_mode,
        do_not_disturb: config.do_not_disturb,
        launch_at_login: config.launch_at_login,
        saved_oauth_clients: config.saved_oauth_clients.clone(),
        unread_count: snap.notifications.len(),
        last_synced_at: snap.last_synced_at,
        has_sync_error: snap.has_sync_error,
        oauth_redirect_uri: OAUTH_REDIRECT_URI.to_string(),
        oauth_scopes: OAUTH_SCOPES.to_string(),
    }
}

fn emit_state(app: &AppHandle, config: &AppConfig, snap: &RuntimeSnapshot) {
    let dto = build_state_dto(config, snap);
    let _ = app.emit("state-updated", dto);
}

fn position_toast_corner(win: &tauri::WebviewWindow) {
    let monitor = win
        .primary_monitor()
        .ok()
        .flatten()
        .or_else(|| win.current_monitor().ok().flatten());
    if let Some(monitor) = monitor {
        let scale = monitor.scale_factor();
        let mon_pos = monitor.position();
        let mon_size = monitor.size();
        let win_size = win.outer_size().unwrap_or(tauri::PhysicalSize::new(
            (396.0 * scale) as u32,
            (164.0 * scale) as u32,
        ));
        let margin_x = (8.0 * scale) as i32;
        let x = mon_pos.x + (mon_size.width as i32) - (win_size.width as i32) - margin_x;

        #[cfg(target_os = "windows")]
        let y =
            mon_pos.y + (mon_size.height as i32) - (win_size.height as i32) - (52.0 * scale) as i32;
        #[cfg(not(target_os = "windows"))]
        let y = mon_pos.y + (36.0 * scale) as i32;

        let _ = win.set_position(PhysicalPosition::new(x, y));
    }
}

fn position_and_show_toast_window(app: &AppHandle) {
    let Some(win) = app.get_webview_window("toast") else {
        return;
    };
    position_toast_corner(&win);
    let _ = win.show();
    // Re-apply after show so window managers never recenter the popup
    position_toast_corner(&win);
}

fn push_custom_toast(app: &AppHandle, dto: NotificationItemDto) {
    position_and_show_toast_window(app);
    let _ = app.emit_to("toast", "push-toast", dto);
}

#[tauri::command]
fn get_state(state: State<'_, SharedState>) -> AppStateDto {
    let cfg = state.config.lock().unwrap();
    let snap = state.snapshot.lock().unwrap();
    build_state_dto(&cfg, &snap)
}

#[tauri::command]
fn normalize_domain(domain: String) -> Result<(String, String), String> {
    normalize_gitlab_domain(&domain)
}

#[tauri::command]
fn open_external_url(url: String) -> Result<(), String> {
    open::that(&url).map_err(|e| format!("Failed to open browser: {}", e))
}

#[tauri::command]
async fn start_oauth(
    app: AppHandle,
    state: State<'_, SharedState>,
    domain: String,
    client_id: String,
    client_secret: Option<String>,
) -> Result<AppStateDto, String> {
    let saved_pair = normalize_gitlab_domain(&domain)
        .ok()
        .map(|(_, norm)| (norm, client_id.trim().to_string()));

    let account = run_oauth_pkce_flow(&domain, &client_id, client_secret.as_deref())
        .await
        .map_err(|e| e.to_string())?;

    let dto = {
        let mut cfg = state.config.lock().unwrap();
        if let Some((dom, cid)) = saved_pair {
            cfg.saved_oauth_clients.insert(dom, cid);
        }
        cfg.accounts
            .retain(|a| !(a.domain == account.domain && a.user_id == account.user_id));
        cfg.accounts.push(account);
        save_config(&cfg)?;
        let snap = state.snapshot.lock().unwrap();
        emit_state(&app, &cfg, &snap);
        build_state_dto(&cfg, &snap)
    };

    let _ = state.daemon_tx.send(DaemonCommand::ConfigUpdated);
    let _ = state.daemon_tx.send(DaemonCommand::SyncNow);
    Ok(dto)
}

#[tauri::command]
async fn connect_pat(
    app: AppHandle,
    state: State<'_, SharedState>,
    domain: String,
    token: String,
) -> Result<AppStateDto, String> {
    let account = authenticate_with_pat(&domain, &token)
        .await
        .map_err(|e| e.to_string())?;

    let dto = {
        let mut cfg = state.config.lock().unwrap();
        cfg.accounts
            .retain(|a| !(a.domain == account.domain && a.user_id == account.user_id));
        cfg.accounts.push(account);
        save_config(&cfg)?;
        let snap = state.snapshot.lock().unwrap();
        emit_state(&app, &cfg, &snap);
        build_state_dto(&cfg, &snap)
    };

    let _ = state.daemon_tx.send(DaemonCommand::ConfigUpdated);
    let _ = state.daemon_tx.send(DaemonCommand::SyncNow);
    Ok(dto)
}

#[tauri::command]
fn toggle_account(
    app: AppHandle,
    state: State<'_, SharedState>,
    account_id: Uuid,
    enabled: bool,
) -> Result<AppStateDto, String> {
    let dto = {
        let mut cfg = state.config.lock().unwrap();
        if let Some(acc) = cfg.accounts.iter_mut().find(|a| a.id == account_id) {
            acc.enabled = enabled;
        }
        save_config(&cfg)?;
        let snap = state.snapshot.lock().unwrap();
        emit_state(&app, &cfg, &snap);
        build_state_dto(&cfg, &snap)
    };
    let _ = state.daemon_tx.send(DaemonCommand::SyncNow);
    Ok(dto)
}

#[tauri::command]
fn remove_account(
    app: AppHandle,
    state: State<'_, SharedState>,
    account_id: Uuid,
) -> Result<AppStateDto, String> {
    let dto = {
        let mut cfg = state.config.lock().unwrap();
        cfg.accounts.retain(|a| a.id != account_id);
        save_config(&cfg)?;
        let snap = state.snapshot.lock().unwrap();
        emit_state(&app, &cfg, &snap);
        build_state_dto(&cfg, &snap)
    };
    let _ = state.daemon_tx.send(DaemonCommand::SyncNow);
    Ok(dto)
}

#[tauri::command]
fn update_settings(
    app: AppHandle,
    state: State<'_, SharedState>,
    payload: UpdateSettingsPayload,
) -> Result<AppStateDto, String> {
    let dto = {
        let mut cfg = state.config.lock().unwrap();
        if let Some(secs) = payload.poll_interval_secs {
            cfg.poll_interval_secs = secs.clamp(10, 3600);
        }
        if let Some(theme) = payload.theme {
            cfg.theme = theme;
        }
        if let Some(desktop) = payload.desktop_notifications {
            cfg.desktop_notifications = desktop;
        }
        if let Some(mode) = payload.notification_mode {
            cfg.notification_mode = mode;
        }
        if let Some(dnd) = payload.do_not_disturb {
            cfg.do_not_disturb = dnd;
        }
        if let Some(launch) = payload.launch_at_login {
            autostart::set_enabled(launch)?;
            cfg.launch_at_login = launch;
        }
        save_config(&cfg)?;
        let snap = state.snapshot.lock().unwrap();
        emit_state(&app, &cfg, &snap);
        build_state_dto(&cfg, &snap)
    };
    let _ = state.daemon_tx.send(DaemonCommand::ConfigUpdated);
    Ok(dto)
}

#[tauri::command]
fn sync_now(state: State<'_, SharedState>) {
    let _ = state.daemon_tx.send(DaemonCommand::SyncNow);
}

#[tauri::command]
fn mark_done(state: State<'_, SharedState>, account_id: Uuid, todo_id: u64) {
    let _ = state.daemon_tx.send(DaemonCommand::MarkDone {
        account_id,
        todo_id,
    });
}

#[tauri::command]
fn mark_all_done(state: State<'_, SharedState>) {
    let _ = state.daemon_tx.send(DaemonCommand::MarkAllDone);
}

#[tauri::command]
fn test_notification(app: AppHandle, state: State<'_, SharedState>) {
    let mode = state.config.lock().unwrap().notification_mode;
    let sample = NotificationItemDto {
        key: format!("test:{}", Uuid::new_v4()),
        account_id: Uuid::nil(),
        todo_id: 0,
        project: "gitlab/git-noti".to_string(),
        reason: "Review".to_string(),
        reason_code: "review_requested".to_string(),
        target_ref: "!42".to_string(),
        title: "GitNoti custom floating alert is working!".to_string(),
        author: "gitnoti-bot".to_string(),
        target_url: "https://github.com/letrogthien/git-noti".to_string(),
        created_at: Utc::now(),
        is_test: true,
    };
    match mode {
        NotificationMode::CustomToast => push_custom_toast(&app, sample),
        NotificationMode::NativeOs => send_test_notification(),
        NotificationMode::Both => {
            push_custom_toast(&app, sample);
            send_test_notification();
        }
    }
}

#[tauri::command]
fn resize_toast_window(app: AppHandle, height: f64) {
    if let Some(win) = app.get_webview_window("toast") {
        let clamped = height.clamp(148.0, 480.0);
        let _ = win.set_size(Size::Logical(LogicalSize::new(396.0, clamped)));
        position_toast_corner(&win);
    }
}

#[tauri::command]
fn dismiss_toast_window(app: AppHandle) {
    if let Some(win) = app.get_webview_window("toast") {
        let _ = win.hide();
    }
}

#[tauri::command]
fn hide_to_tray(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateInfoDto {
    pub available: bool,
    pub current_version: String,
    pub version: Option<String>,
    pub body: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateProgressDto {
    pub downloaded: u64,
    pub total: Option<u64>,
    pub percent: Option<u8>,
}

#[tauri::command]
async fn check_update(app: AppHandle) -> Result<UpdateInfoDto, String> {
    let current_version = app.package_info().version.to_string();
    let updater = app
        .updater()
        .map_err(|e| format!("Updater unavailable: {}", e))?;
    match updater
        .check()
        .await
        .map_err(|e| format!("Update check failed: {}", e))?
    {
        Some(update) => Ok(UpdateInfoDto {
            available: true,
            current_version,
            version: Some(update.version),
            body: update.body,
        }),
        None => Ok(UpdateInfoDto {
            available: false,
            current_version,
            version: None,
            body: None,
        }),
    }
}

#[tauri::command]
async fn install_update(app: AppHandle) -> Result<(), String> {
    let updater = app
        .updater()
        .map_err(|e| format!("Updater unavailable: {}", e))?;
    let Some(update) = updater
        .check()
        .await
        .map_err(|e| format!("Update check failed: {}", e))?
    else {
        return Err("Already on the latest version".to_string());
    };

    let app_for_progress = app.clone();
    let mut downloaded: u64 = 0;
    update
        .download_and_install(
            move |chunk_len, content_len| {
                downloaded = downloaded.saturating_add(chunk_len as u64);
                let percent = content_len.and_then(|total| {
                    downloaded
                        .saturating_mul(100)
                        .checked_div(total)
                        .map(|p| p.min(100) as u8)
                });
                let _ = app_for_progress.emit(
                    "update-progress",
                    UpdateProgressDto {
                        downloaded,
                        total: content_len,
                        percent,
                    },
                );
            },
            || {},
        )
        .await
        .map_err(|e| format!("Failed to install update: {}", e))?;

    app.restart();
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

fn position_main_near_tray(win: &tauri::WebviewWindow) {
    let monitor = win
        .primary_monitor()
        .ok()
        .flatten()
        .or_else(|| win.current_monitor().ok().flatten());
    if let Some(monitor) = monitor {
        let scale = monitor.scale_factor();
        let mon_pos = monitor.position();
        let mon_size = monitor.size();
        let win_size = win.outer_size().unwrap_or(tauri::PhysicalSize::new(
            (436.0 * scale) as u32,
            (596.0 * scale) as u32,
        ));
        let margin_x = (8.0 * scale) as i32;
        let x = mon_pos.x + (mon_size.width as i32) - (win_size.width as i32) - margin_x;

        #[cfg(target_os = "windows")]
        let y =
            mon_pos.y + (mon_size.height as i32) - (win_size.height as i32) - (48.0 * scale) as i32;
        #[cfg(not(target_os = "windows"))]
        let y = mon_pos.y + (34.0 * scale) as i32;

        let _ = win.set_position(PhysicalPosition::new(x, y));
    }
}

fn snap_main_after_show(app: &AppHandle) {
    let app_clone = app.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(Duration::from_millis(60)).await;
        if let Some(win) = app_clone.get_webview_window("main") {
            position_main_near_tray(&win);
        }
    });
}

fn toggle_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        if win.is_visible().unwrap_or(false) {
            let _ = win.hide();
        } else {
            position_main_near_tray(&win);
            let _ = win.show();
            let _ = win.unminimize();
            position_main_near_tray(&win);
            let _ = win.set_focus();
            snap_main_after_show(app);
        }
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        position_main_near_tray(&win);
        let _ = win.show();
        let _ = win.unminimize();
        position_main_near_tray(&win);
        let _ = win.set_focus();
        snap_main_after_show(app);
    }
}

fn update_tray_icon_and_menu(
    app: &AppHandle,
    unread: usize,
    dnd: bool,
    has_error: bool,
    items: &[NotificationItem],
    tray_urls: &Arc<Mutex<HashMap<String, String>>>,
) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };

    // Dynamically update HiDPI tray icon based on live state
    let icon_bytes = if dnd {
        TRAY_ICON_DND
    } else if has_error {
        TRAY_ICON_ERROR
    } else if unread > 0 {
        TRAY_ICON_UNREAD
    } else {
        TRAY_ICON_IDLE
    };
    if let Ok(img) = Image::from_bytes(icon_bytes) {
        let _ = tray.set_icon(Some(img));
    }

    let mut url_map = HashMap::new();
    let open_label = if has_error {
        "Open GitNoti · Sync issue".to_string()
    } else if unread > 0 {
        format!("Open GitNoti ({} unread)", unread)
    } else {
        "Open GitNoti".to_string()
    };

    let mut builder = MenuBuilder::new(app);
    if let Ok(open_item) = MenuItemBuilder::with_id("open", open_label).build(app) {
        builder = builder.item(&open_item);
    }

    if !items.is_empty() {
        builder = builder.separator();
        for (idx, item) in items.iter().take(6).enumerate() {
            let id = format!("noti_{}", idx);
            let short = truncate_chars(item.title(), 38);
            let label = format!(
                "• {} {} — {}",
                item.project_display(),
                item.target_ref(),
                short
            );
            url_map.insert(id.clone(), item.todo.target_url.clone());
            if let Ok(entry) = MenuItemBuilder::with_id(id, label).build(app) {
                builder = builder.item(&entry);
            }
        }
    }

    builder = builder.separator();
    if let Ok(sync_item) = MenuItemBuilder::with_id("sync", "Sync Now").build(app) {
        builder = builder.item(&sync_item);
    }
    if unread > 0 {
        if let Ok(done_all) = MenuItemBuilder::with_id("mark_all", "Mark All Done").build(app) {
            builder = builder.item(&done_all);
        }
    }
    if let Ok(test_item) = MenuItemBuilder::with_id("test_noti", "Test Alert").build(app) {
        builder = builder.item(&test_item);
    }
    if let Ok(dnd_item) = CheckMenuItemBuilder::with_id("dnd", "Do Not Disturb")
        .checked(dnd)
        .build(app)
    {
        builder = builder.item(&dnd_item);
    }

    builder = builder.separator();
    if let Ok(quit_item) = MenuItemBuilder::with_id("quit", "Quit GitNoti").build(app) {
        builder = builder.item(&quit_item);
    }

    if let Ok(menu) = builder.build() {
        *tray_urls.lock().unwrap() = url_map;
        let _ = tray.set_menu(Some(menu));
    }

    let tip = if dnd {
        format!("GitNoti ({} unread · DND)", unread)
    } else if has_error {
        "GitNoti — Sync error".to_string()
    } else if unread > 0 {
        format!("GitNoti ({} unread)", unread)
    } else {
        "GitNoti — All caught up".to_string()
    };
    let _ = tray.set_tooltip(Some(tip));
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let head: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{}…", head)
    }
}

#[allow(clippy::too_many_arguments)]
async fn run_background_daemon(
    app: AppHandle,
    shared_config: Arc<Mutex<AppConfig>>,
    snapshot: Arc<Mutex<RuntimeSnapshot>>,
    tray_urls: Arc<Mutex<HashMap<String, String>>>,
    noti_tx: UnboundedSender<NotiAction>,
    mut daemon_rx: UnboundedReceiver<DaemonCommand>,
    mut noti_rx: UnboundedReceiver<NotiAction>,
) {
    let mut current_items: Vec<NotificationItem> = Vec::new();

    sync_all_accounts(
        &app,
        &shared_config,
        &snapshot,
        &tray_urls,
        &noti_tx,
        &mut current_items,
    )
    .await;

    let mut poll_secs = shared_config
        .lock()
        .unwrap()
        .poll_interval_secs
        .clamp(10, 3600);
    let mut ticker = tokio::time::interval(Duration::from_secs(poll_secs));
    ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    ticker.tick().await;

    loop {
        tokio::select! {
            _ = ticker.tick() => {
                sync_all_accounts(
                    &app,
                    &shared_config,
                    &snapshot,
                    &tray_urls,
                    &noti_tx,
                    &mut current_items,
                ).await;
            }
            Some(cmd) = daemon_rx.recv() => {
                match cmd {
                    DaemonCommand::SyncNow => {
                        sync_all_accounts(
                            &app,
                            &shared_config,
                            &snapshot,
                            &tray_urls,
                            &noti_tx,
                            &mut current_items,
                        ).await;
                    }
                    DaemonCommand::ConfigUpdated => {
                        let (new_secs, dnd) = {
                            let cfg = shared_config.lock().unwrap();
                            (cfg.poll_interval_secs.clamp(10, 3600), cfg.do_not_disturb)
                        };
                        if new_secs != poll_secs {
                            poll_secs = new_secs;
                            ticker = tokio::time::interval(Duration::from_secs(poll_secs));
                            ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
                            ticker.tick().await;
                        }
                        let has_err = snapshot.lock().unwrap().has_sync_error;
                        update_tray_icon_and_menu(&app, current_items.len(), dnd, has_err, &current_items, &tray_urls);
                    }
                    DaemonCommand::MarkDone { account_id, todo_id } => {
                        mark_single_done(
                            &app,
                            &shared_config,
                            &snapshot,
                            &tray_urls,
                            &mut current_items,
                            account_id,
                            todo_id,
                        ).await;
                    }
                    DaemonCommand::MarkAllDone => {
                        let accounts: Vec<Account> = {
                            let cfg = shared_config.lock().unwrap();
                            cfg.accounts.iter().filter(|a| a.enabled).cloned().collect()
                        };
                        for acc in accounts {
                            let client = GitLabClient::from_account(&acc);
                            let _ = client.mark_all_todos_done().await;
                        }
                        current_items.clear();
                        let dnd = {
                            let mut cfg = shared_config.lock().unwrap();
                            cfg.notified_keys.clear();
                            let _ = save_config(&cfg);
                            let mut snap = snapshot.lock().unwrap();
                            snap.notifications.clear();
                            emit_state(&app, &cfg, &snap);
                            cfg.do_not_disturb
                        };
                        update_tray_icon_and_menu(&app, 0, dnd, false, &current_items, &tray_urls);
                    }
                }
            }
            Some(noti_act) = noti_rx.recv() => {
                match noti_act {
                    NotiAction::MarkDone { account_id, todo_id } => {
                        mark_single_done(
                            &app,
                            &shared_config,
                            &snapshot,
                            &tray_urls,
                            &mut current_items,
                            account_id,
                            todo_id,
                        ).await;
                    }
                }
            }
        }
    }
}

async fn mark_single_done(
    app: &AppHandle,
    shared_config: &Arc<Mutex<AppConfig>>,
    snapshot: &Arc<Mutex<RuntimeSnapshot>>,
    tray_urls: &Arc<Mutex<HashMap<String, String>>>,
    current_items: &mut Vec<NotificationItem>,
    account_id: Uuid,
    todo_id: u64,
) {
    let acc_opt = {
        let cfg = shared_config.lock().unwrap();
        cfg.accounts.iter().find(|a| a.id == account_id).cloned()
    };
    if let Some(acc) = acc_opt {
        let client = GitLabClient::from_account(&acc);
        if client.mark_todo_done(todo_id).await.is_ok() {
            let key = format!("{}:{}", account_id, todo_id);
            current_items.retain(|i| !(i.account_id == account_id && i.todo.id == todo_id));
            let (dnd, has_err) = {
                let mut cfg = shared_config.lock().unwrap();
                cfg.notified_keys.remove(&key);
                let _ = save_config(&cfg);
                let mut snap = snapshot.lock().unwrap();
                snap.notifications = current_items
                    .iter()
                    .map(NotificationItemDto::from)
                    .collect();
                emit_state(app, &cfg, &snap);
                (cfg.do_not_disturb, snap.has_sync_error)
            };
            update_tray_icon_and_menu(
                app,
                current_items.len(),
                dnd,
                has_err,
                current_items,
                tray_urls,
            );
        }
    }
}

async fn sync_all_accounts(
    app: &AppHandle,
    shared_config: &Arc<Mutex<AppConfig>>,
    snapshot: &Arc<Mutex<RuntimeSnapshot>>,
    tray_urls: &Arc<Mutex<HashMap<String, String>>>,
    noti_tx: &UnboundedSender<NotiAction>,
    current_items: &mut Vec<NotificationItem>,
) {
    let (accounts, desktop_enabled, mode, dnd) = {
        let cfg = shared_config.lock().unwrap();
        (
            cfg.accounts
                .iter()
                .filter(|a| a.enabled)
                .cloned()
                .collect::<Vec<_>>(),
            cfg.desktop_notifications,
            cfg.notification_mode,
            cfg.do_not_disturb,
        )
    };

    if accounts.is_empty() {
        current_items.clear();
        {
            let cfg = shared_config.lock().unwrap();
            let mut snap = snapshot.lock().unwrap();
            snap.notifications.clear();
            snap.has_sync_error = false;
            emit_state(app, &cfg, &snap);
        }
        update_tray_icon_and_menu(app, 0, dnd, false, current_items, tray_urls);
        return;
    }

    let mut fetched = Vec::new();
    let mut refreshed = Vec::new();
    let mut all_succeeded = true;

    for mut acc in accounts {
        if acc.needs_token_refresh() {
            if let Ok(updated) = refresh_oauth_token(&acc).await {
                acc = updated.clone();
                refreshed.push(updated);
            }
        }
        let client = GitLabClient::from_account(&acc);
        match client.list_pending_todos().await {
            Ok(todos) => {
                for todo in todos {
                    fetched.push(NotificationItem {
                        account_id: acc.id,
                        account_domain: acc.domain.clone(),
                        todo,
                    });
                }
            }
            Err(e) => {
                all_succeeded = false;
                tracing::warn!("Sync failed for {} (@{}): {}", acc.domain, acc.username, e);
            }
        }
    }

    fetched.sort_by_key(|a| std::cmp::Reverse(a.todo.created_at));

    let newly_arrived: Vec<NotificationItem> = {
        let mut cfg = shared_config.lock().unwrap();
        let mut dirty = false;

        if !refreshed.is_empty() {
            for updated in refreshed {
                if let Some(slot) = cfg.accounts.iter_mut().find(|a| a.id == updated.id) {
                    *slot = updated;
                }
            }
            dirty = true;
        }

        let mut new_items = Vec::new();
        let fetched_keys: HashSet<String> = fetched.iter().map(|i| i.key()).collect();

        if !cfg.has_seeded_initial_sync {
            for k in &fetched_keys {
                cfg.notified_keys.insert(k.clone());
            }
            cfg.has_seeded_initial_sync = true;
            dirty = true;
        } else {
            for item in &fetched {
                let key = item.key();
                if !cfg.notified_keys.contains(&key) {
                    new_items.push(item.clone());
                    cfg.notified_keys.insert(key);
                    dirty = true;
                }
            }
            if all_succeeded {
                let before = cfg.notified_keys.len();
                cfg.notified_keys.retain(|k| fetched_keys.contains(k));
                if cfg.notified_keys.len() != before {
                    dirty = true;
                }
            }
        }

        if dirty {
            let _ = save_config(&cfg);
        }

        let mut snap = snapshot.lock().unwrap();
        snap.notifications = fetched.iter().map(NotificationItemDto::from).collect();
        snap.last_synced_at = Some(Utc::now());
        snap.has_sync_error = !all_succeeded;
        emit_state(app, &cfg, &snap);

        new_items
    };

    if desktop_enabled && !dnd {
        for item in newly_arrived.iter().take(5) {
            match mode {
                NotificationMode::CustomToast => {
                    push_custom_toast(app, NotificationItemDto::from(item));
                }
                NotificationMode::NativeOs => {
                    send_desktop_notification(item, noti_tx.clone());
                }
                NotificationMode::Both => {
                    push_custom_toast(app, NotificationItemDto::from(item));
                    send_desktop_notification(item, noti_tx.clone());
                }
            }
        }
    }

    let unread = fetched.len();
    *current_items = fetched;
    update_tray_icon_and_menu(app, unread, dnd, !all_succeeded, current_items, tray_urls);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("git_noti=info")),
        )
        .init();

    let mut initial_config = load_config();
    initial_config.launch_at_login = autostart::is_enabled();
    let start_visible = initial_config.accounts.is_empty();
    let shared_config = Arc::new(Mutex::new(initial_config));
    let snapshot = Arc::new(Mutex::new(RuntimeSnapshot::default()));
    let tray_urls: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(HashMap::new()));
    let (daemon_tx, daemon_rx) = tokio_mpsc::unbounded_channel();
    let (noti_tx, noti_rx) = tokio_mpsc::unbounded_channel();

    let setup_config = Arc::clone(&shared_config);
    let setup_snapshot = Arc::clone(&snapshot);
    let setup_urls = Arc::clone(&tray_urls);
    let setup_daemon_tx = daemon_tx.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(SharedState {
            config: Arc::clone(&shared_config),
            snapshot: Arc::clone(&snapshot),
            daemon_tx: daemon_tx.clone(),
        })
        .invoke_handler(tauri::generate_handler![
            get_state,
            normalize_domain,
            open_external_url,
            start_oauth,
            connect_pat,
            toggle_account,
            remove_account,
            update_settings,
            sync_now,
            mark_done,
            mark_all_done,
            test_notification,
            resize_toast_window,
            dismiss_toast_window,
            hide_to_tray,
            check_update,
            install_update,
            quit_app,
        ])
        .on_window_event(|window, event| {
            // Closing main/toast window hides to tray instead of quitting
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .setup(move |app| {
            let app_handle = app.handle().clone();

            // Periodic silent update check (15s after launch, then every 6 hours)
            let update_handle = app_handle.clone();
            tauri::async_runtime::spawn(async move {
                tokio::time::sleep(Duration::from_secs(15)).await;
                let mut ticker = tokio::time::interval(Duration::from_secs(6 * 3600));
                ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
                loop {
                    ticker.tick().await;
                    if let Ok(updater) = update_handle.updater() {
                        if let Ok(Some(update)) = updater.check().await {
                            let info = UpdateInfoDto {
                                available: true,
                                current_version: update_handle.package_info().version.to_string(),
                                version: Some(update.version),
                                body: update.body,
                            };
                            let _ = update_handle.emit("update-available", info);
                        }
                    }
                }
            });

            // Force true transparent WebView2/WebKit background so rounded corners
            // never show a white or gray rectangular box on Windows or Linux.
            for label in ["main", "toast"] {
                if let Some(win) = app.get_webview_window(label) {
                    let _ = win.set_background_color(Some(Color(0, 0, 0, 0)));
                }
            }

            let tray_cfg = Arc::clone(&setup_config);
            let tray_snap = Arc::clone(&setup_snapshot);
            let tray_urls_ev = Arc::clone(&setup_urls);
            let tray_daemon_tx = setup_daemon_tx.clone();

            let initial_dnd = setup_config.lock().unwrap().do_not_disturb;
            let initial_icon = Image::from_bytes(if initial_dnd {
                TRAY_ICON_DND
            } else {
                TRAY_ICON_IDLE
            })
            .expect("Invalid embedded tray icon");

            TrayIconBuilder::with_id(TRAY_ID)
                .icon(initial_icon)
                .tooltip("GitNoti — GitLab Notifications")
                .show_menu_on_left_click(false)
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        toggle_main_window(tray.app_handle());
                    }
                })
                .on_menu_event(move |app, event| {
                    let id = event.id().as_ref();
                    match id {
                        "open" => show_main_window(app),
                        "sync" => {
                            let _ = tray_daemon_tx.send(DaemonCommand::SyncNow);
                        }
                        "mark_all" => {
                            let _ = tray_daemon_tx.send(DaemonCommand::MarkAllDone);
                        }
                        "test_noti" => {
                            let mode = tray_cfg.lock().unwrap().notification_mode;
                            let sample = NotificationItemDto {
                                key: format!("test:{}", Uuid::new_v4()),
                                account_id: Uuid::nil(),
                                todo_id: 0,
                                project: "gitlab/git-noti".to_string(),
                                reason: "Review".to_string(),
                                reason_code: "review_requested".to_string(),
                                target_ref: "!42".to_string(),
                                title: "GitNoti custom floating alert is working!".to_string(),
                                author: "gitnoti-bot".to_string(),
                                target_url: "https://github.com/letrogthien/git-noti".to_string(),
                                created_at: Utc::now(),
                                is_test: true,
                            };
                            match mode {
                                NotificationMode::CustomToast => push_custom_toast(app, sample),
                                NotificationMode::NativeOs => send_test_notification(),
                                NotificationMode::Both => {
                                    push_custom_toast(app, sample);
                                    send_test_notification();
                                }
                            }
                        }
                        "dnd" => {
                            {
                                let mut cfg = tray_cfg.lock().unwrap();
                                cfg.do_not_disturb = !cfg.do_not_disturb;
                                let _ = save_config(&cfg);
                                let snap = tray_snap.lock().unwrap();
                                emit_state(app, &cfg, &snap);
                            }
                            let _ = tray_daemon_tx.send(DaemonCommand::ConfigUpdated);
                        }
                        "quit" => {
                            app.exit(0);
                        }
                        other if other.starts_with("noti_") => {
                            if let Some(url) = tray_urls_ev.lock().unwrap().get(other).cloned() {
                                let _ = open::that(&url);
                            }
                        }
                        _ => {}
                    }
                })
                .build(app)?;

            update_tray_icon_and_menu(&app_handle, 0, initial_dnd, false, &[], &setup_urls);

            // Show window automatically ONLY on first run when no accounts exist
            if start_visible {
                show_main_window(&app_handle);
            }

            // Spawn always-on background polling & notification daemon
            tauri::async_runtime::spawn(run_background_daemon(
                app_handle,
                setup_config,
                setup_snapshot,
                setup_urls,
                noti_tx,
                daemon_rx,
                noti_rx,
            ));

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running GitNoti");
}
