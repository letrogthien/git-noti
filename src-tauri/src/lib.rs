mod config;
mod gitlab;
mod models;
mod notify;
mod storage;

use config::AppConfig;
use gitlab::auth::{
    authenticate_with_pat, refresh_oauth_token, run_oauth_pkce_flow, OAUTH_REDIRECT_URI,
    OAUTH_SCOPES,
};
use gitlab::client::GitLabClient;
use models::{normalize_gitlab_domain, Account, AppTheme, NotificationItem};
use notify::{send_desktop_notification, send_test_notification, NotiAction};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use storage::{load_config, save_config};
use tauri::menu::{CheckMenuItemBuilder, MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tokio::sync::mpsc::{self as tokio_mpsc, UnboundedReceiver, UnboundedSender};
use uuid::Uuid;

const TRAY_ID: &str = "gitnoti-tray";

enum DaemonCommand {
    SyncNow,
    ConfigUpdated,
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
pub struct AppStateDto {
    pub accounts: Vec<AccountSummary>,
    pub poll_interval_secs: u64,
    pub theme: AppTheme,
    pub desktop_notifications: bool,
    pub do_not_disturb: bool,
    pub saved_oauth_clients: HashMap<String, String>,
    pub unread_count: usize,
    pub oauth_redirect_uri: String,
    pub oauth_scopes: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSettingsPayload {
    pub poll_interval_secs: Option<u64>,
    pub theme: Option<AppTheme>,
    pub desktop_notifications: Option<bool>,
    pub do_not_disturb: Option<bool>,
}

struct SharedState {
    config: Arc<Mutex<AppConfig>>,
    unread_count: Arc<Mutex<usize>>,
    daemon_tx: UnboundedSender<DaemonCommand>,
}

fn build_state_dto(config: &AppConfig, unread_count: usize) -> AppStateDto {
    AppStateDto {
        accounts: config.accounts.iter().map(AccountSummary::from).collect(),
        poll_interval_secs: config.poll_interval_secs,
        theme: config.theme,
        desktop_notifications: config.desktop_notifications,
        do_not_disturb: config.do_not_disturb,
        saved_oauth_clients: config.saved_oauth_clients.clone(),
        unread_count,
        oauth_redirect_uri: OAUTH_REDIRECT_URI.to_string(),
        oauth_scopes: OAUTH_SCOPES.to_string(),
    }
}

fn emit_state(app: &AppHandle, config: &AppConfig, unread_count: usize) {
    let dto = build_state_dto(config, unread_count);
    let _ = app.emit("state-updated", dto);
}

#[tauri::command]
fn get_state(state: State<'_, SharedState>) -> AppStateDto {
    let cfg = state.config.lock().unwrap();
    let unread = *state.unread_count.lock().unwrap();
    build_state_dto(&cfg, unread)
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
        let unread = *state.unread_count.lock().unwrap();
        emit_state(&app, &cfg, unread);
        build_state_dto(&cfg, unread)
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
        let unread = *state.unread_count.lock().unwrap();
        emit_state(&app, &cfg, unread);
        build_state_dto(&cfg, unread)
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
        let unread = *state.unread_count.lock().unwrap();
        emit_state(&app, &cfg, unread);
        build_state_dto(&cfg, unread)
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
        let unread = *state.unread_count.lock().unwrap();
        emit_state(&app, &cfg, unread);
        build_state_dto(&cfg, unread)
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
        if let Some(dnd) = payload.do_not_disturb {
            cfg.do_not_disturb = dnd;
        }
        save_config(&cfg)?;
        let unread = *state.unread_count.lock().unwrap();
        emit_state(&app, &cfg, unread);
        build_state_dto(&cfg, unread)
    };
    let _ = state.daemon_tx.send(DaemonCommand::ConfigUpdated);
    Ok(dto)
}

#[tauri::command]
fn sync_now(state: State<'_, SharedState>) {
    let _ = state.daemon_tx.send(DaemonCommand::SyncNow);
}

#[tauri::command]
fn mark_all_done(state: State<'_, SharedState>) {
    let _ = state.daemon_tx.send(DaemonCommand::MarkAllDone);
}

#[tauri::command]
fn test_notification() {
    send_test_notification();
}

#[tauri::command]
fn hide_to_tray(app: AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.hide();
    }
}

#[tauri::command]
fn quit_app(app: AppHandle) {
    app.exit(0);
}

fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

fn rebuild_tray_menu(
    app: &AppHandle,
    unread: usize,
    dnd: bool,
    items: &[NotificationItem],
    tray_urls: &Arc<Mutex<HashMap<String, String>>>,
) {
    let Some(tray) = app.tray_by_id(TRAY_ID) else {
        return;
    };

    let mut url_map = HashMap::new();
    let status_text = if unread > 0 {
        format!("GitNoti · {} unread", unread)
    } else {
        "GitNoti · All caught up".to_string()
    };

    let mut builder = MenuBuilder::new(app);
    if let Ok(header) = MenuItemBuilder::with_id("status", status_text)
        .enabled(false)
        .build(app)
    {
        builder = builder.item(&header);
    }

    if !items.is_empty() {
        builder = builder.separator();
        for (idx, item) in items.iter().take(10).enumerate() {
            let id = format!("noti_{}", idx);
            let short = truncate_chars(item.title(), 44);
            let label = format!(
                "[{}] {} · {}",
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
    if let Ok(sync_item) = MenuItemBuilder::with_id("sync", "↻ Sync Now").build(app) {
        builder = builder.item(&sync_item);
    }
    if unread > 0 {
        if let Ok(done_all) = MenuItemBuilder::with_id("mark_all", "✓ Mark All Done").build(app) {
            builder = builder.item(&done_all);
        }
    }
    if let Ok(test_item) = MenuItemBuilder::with_id("test_noti", "🔔 Test Notification").build(app)
    {
        builder = builder.item(&test_item);
    }
    if let Ok(dnd_item) = CheckMenuItemBuilder::with_id("dnd", "Do Not Disturb")
        .checked(dnd)
        .build(app)
    {
        builder = builder.item(&dnd_item);
    }

    builder = builder.separator();
    if let Ok(settings_item) =
        MenuItemBuilder::with_id("settings", "⚙ Settings & Accounts").build(app)
    {
        builder = builder.item(&settings_item);
    }
    if let Ok(quit_item) = MenuItemBuilder::with_id("quit", "Quit GitNoti").build(app) {
        builder = builder.item(&quit_item);
    }

    if let Ok(menu) = builder.build() {
        *tray_urls.lock().unwrap() = url_map;
        let _ = tray.set_menu(Some(menu));
    }

    let tip = if dnd {
        format!("GitNoti ({} unread · DND)", unread)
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
    unread_count: Arc<Mutex<usize>>,
    tray_urls: Arc<Mutex<HashMap<String, String>>>,
    noti_tx: UnboundedSender<NotiAction>,
    mut daemon_rx: UnboundedReceiver<DaemonCommand>,
    mut noti_rx: UnboundedReceiver<NotiAction>,
) {
    let mut current_items: Vec<NotificationItem> = Vec::new();

    sync_all_accounts(
        &app,
        &shared_config,
        &unread_count,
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
                    &unread_count,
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
                            &unread_count,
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
                        let unread = current_items.len();
                        *unread_count.lock().unwrap() = unread;
                        rebuild_tray_menu(&app, unread, dnd, &current_items, &tray_urls);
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
                            emit_state(&app, &cfg, 0);
                            cfg.do_not_disturb
                        };
                        *unread_count.lock().unwrap() = 0;
                        rebuild_tray_menu(&app, 0, dnd, &current_items, &tray_urls);
                    }
                }
            }
            Some(noti_act) = noti_rx.recv() => {
                match noti_act {
                    NotiAction::MarkDone { account_id, todo_id } => {
                        let acc_opt = {
                            let cfg = shared_config.lock().unwrap();
                            cfg.accounts.iter().find(|a| a.id == account_id).cloned()
                        };
                        if let Some(acc) = acc_opt {
                            let client = GitLabClient::from_account(&acc);
                            if client.mark_todo_done(todo_id).await.is_ok() {
                                current_items.retain(|i| !(i.account_id == account_id && i.todo.id == todo_id));
                                let unread = current_items.len();
                                *unread_count.lock().unwrap() = unread;
                                let dnd = {
                                    let cfg = shared_config.lock().unwrap();
                                    emit_state(&app, &cfg, unread);
                                    cfg.do_not_disturb
                                };
                                rebuild_tray_menu(&app, unread, dnd, &current_items, &tray_urls);
                            }
                        }
                    }
                }
            }
        }
    }
}

async fn sync_all_accounts(
    app: &AppHandle,
    shared_config: &Arc<Mutex<AppConfig>>,
    unread_count: &Arc<Mutex<usize>>,
    tray_urls: &Arc<Mutex<HashMap<String, String>>>,
    noti_tx: &UnboundedSender<NotiAction>,
    current_items: &mut Vec<NotificationItem>,
) {
    let (accounts, desktop_enabled, dnd) = {
        let cfg = shared_config.lock().unwrap();
        (
            cfg.accounts
                .iter()
                .filter(|a| a.enabled)
                .cloned()
                .collect::<Vec<_>>(),
            cfg.desktop_notifications,
            cfg.do_not_disturb,
        )
    };

    if accounts.is_empty() {
        current_items.clear();
        *unread_count.lock().unwrap() = 0;
        rebuild_tray_menu(app, 0, dnd, current_items, tray_urls);
        let cfg = shared_config.lock().unwrap();
        emit_state(app, &cfg, 0);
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
        emit_state(app, &cfg, fetched.len());
        new_items
    };

    if desktop_enabled && !dnd {
        for item in newly_arrived.iter().take(5) {
            send_desktop_notification(item, noti_tx.clone());
        }
    }

    let unread = fetched.len();
    *unread_count.lock().unwrap() = unread;
    *current_items = fetched;
    rebuild_tray_menu(app, unread, dnd, current_items, tray_urls);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("git_noti=info")),
        )
        .init();

    let initial_config = load_config();
    let start_visible = initial_config.accounts.is_empty();
    let shared_config = Arc::new(Mutex::new(initial_config));
    let unread_count = Arc::new(Mutex::new(0usize));
    let tray_urls: Arc<Mutex<HashMap<String, String>>> = Arc::new(Mutex::new(HashMap::new()));
    let (daemon_tx, daemon_rx) = tokio_mpsc::unbounded_channel();
    let (noti_tx, noti_rx) = tokio_mpsc::unbounded_channel();

    let setup_config = Arc::clone(&shared_config);
    let setup_unread = Arc::clone(&unread_count);
    let setup_urls = Arc::clone(&tray_urls);
    let setup_daemon_tx = daemon_tx.clone();

    tauri::Builder::default()
        .manage(SharedState {
            config: Arc::clone(&shared_config),
            unread_count: Arc::clone(&unread_count),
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
            mark_all_done,
            test_notification,
            hide_to_tray,
            quit_app,
        ])
        .on_window_event(|window, event| {
            // Closing window hides to system tray instead of quitting
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .setup(move |app| {
            let app_handle = app.handle().clone();

            // Build native cross-platform System Tray
            let tray_cfg = Arc::clone(&setup_config);
            let tray_urls_ev = Arc::clone(&setup_urls);
            let tray_daemon_tx = setup_daemon_tx.clone();

            let icon = app
                .default_window_icon()
                .cloned()
                .expect("Missing default window icon");

            TrayIconBuilder::with_id(TRAY_ID)
                .icon(icon)
                .tooltip("GitNoti — GitLab Notifications")
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                })
                .on_menu_event(move |app, event| {
                    let id = event.id().as_ref();
                    match id {
                        "settings" => show_main_window(app),
                        "sync" => {
                            let _ = tray_daemon_tx.send(DaemonCommand::SyncNow);
                        }
                        "mark_all" => {
                            let _ = tray_daemon_tx.send(DaemonCommand::MarkAllDone);
                        }
                        "test_noti" => {
                            send_test_notification();
                        }
                        "dnd" => {
                            {
                                let mut cfg = tray_cfg.lock().unwrap();
                                cfg.do_not_disturb = !cfg.do_not_disturb;
                                let _ = save_config(&cfg);
                                let unread =
                                    *app.state::<SharedState>().unread_count.lock().unwrap();
                                emit_state(app, &cfg, unread);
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

            let initial_dnd = setup_config.lock().unwrap().do_not_disturb;
            rebuild_tray_menu(&app_handle, 0, initial_dnd, &[], &setup_urls);

            // Show window automatically ONLY on first run when no accounts exist
            if start_visible {
                show_main_window(&app_handle);
            }

            // Spawn always-on background polling & OS notification daemon
            tauri::async_runtime::spawn(run_background_daemon(
                app_handle,
                setup_config,
                setup_unread,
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
