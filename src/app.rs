use crate::config::AppConfig;
use crate::gitlab::auth::{authenticate_with_pat, refresh_oauth_token, run_oauth_pkce_flow};
use crate::gitlab::client::GitLabClient;
use crate::models::{normalize_gitlab_domain, Account, AppTheme, NotificationItem};
use crate::notify::{send_desktop_notification, send_test_notification, NotiAction};
use crate::storage::{load_config, save_config};
use crate::tray::{TrayCommand, TrayHandle, TrayNotificationEntry};
use crate::ui::auth_view::{render_auth_view, AuthFormState, AuthViewAction};
use crate::ui::settings::render_settings;
use crate::ui::theme::{apply_theme, Palette};
use egui::{Color32, Context, Margin, RichText, Stroke};
use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc, Mutex,
};
use std::time::{Duration, Instant};
use tokio::runtime::Runtime;
use tokio::sync::mpsc::{self as tokio_mpsc, UnboundedReceiver, UnboundedSender};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveView {
    Settings,
    Auth,
}

enum DaemonCommand {
    SyncNow,
    ConfigUpdated,
}

enum UiEvent {
    AuthSucceeded {
        account: Box<Account>,
        saved_client_id: Option<(String, String)>,
    },
    AuthFailed(String),
    ShowSettings,
    Toast(String, bool),
}

struct ToastMessage {
    text: String,
    is_error: bool,
    expires_at: Instant,
}

pub struct GitNotiApp {
    rt: Runtime,
    shared_config: Arc<Mutex<AppConfig>>,
    unread_count: Arc<AtomicUsize>,
    should_quit: Arc<AtomicBool>,

    view: ActiveView,
    auth_form: AuthFormState,
    toast: Option<ToastMessage>,
    theme_applied: Option<AppTheme>,

    daemon_tx: UnboundedSender<DaemonCommand>,
    ui_tx: std::sync::mpsc::Sender<UiEvent>,
    ui_rx: std::sync::mpsc::Receiver<UiEvent>,
    _tray_handle: Arc<TrayHandle>,
}

impl GitNotiApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = load_config();
        let initial_theme = config.theme;
        let has_accounts = !config.accounts.is_empty();
        apply_theme(&cc.egui_ctx, initial_theme);

        let rt = Runtime::new().expect("Failed to initialize Tokio runtime");
        let shared_config = Arc::new(Mutex::new(config));
        let unread_count = Arc::new(AtomicUsize::new(0));
        let should_quit = Arc::new(AtomicBool::new(false));

        let (daemon_tx, daemon_rx) = tokio_mpsc::unbounded_channel();
        let (tray_tx, tray_rx) = tokio_mpsc::unbounded_channel();
        let (noti_tx, noti_rx) = tokio_mpsc::unbounded_channel();
        let (ui_tx, ui_rx) = std::sync::mpsc::channel();

        let tray_handle = Arc::new(TrayHandle::spawn(tray_tx));

        // Spawn the always-on background engine on Tokio so polling, OS notifications,
        // notification clicks ("Mark Done" / "Open"), and System Tray commands keep
        // working even when the window is hidden (`Visible(false)`).
        rt.spawn(run_background_daemon(
            Arc::clone(&shared_config),
            Arc::clone(&unread_count),
            Arc::clone(&should_quit),
            Arc::clone(&tray_handle),
            cc.egui_ctx.clone(),
            ui_tx.clone(),
            noti_tx,
            daemon_rx,
            tray_rx,
            noti_rx,
        ));

        let initial_view = if has_accounts {
            ActiveView::Settings
        } else {
            ActiveView::Auth
        };

        Self {
            rt,
            shared_config,
            unread_count,
            should_quit,
            view: initial_view,
            auth_form: AuthFormState::with_default_domain(),
            toast: None,
            theme_applied: Some(initial_theme),
            daemon_tx,
            ui_tx,
            ui_rx,
            _tray_handle: tray_handle,
        }
    }

    fn show_toast(&mut self, text: impl Into<String>, is_error: bool) {
        self.toast = Some(ToastMessage {
            text: text.into(),
            is_error,
            expires_at: Instant::now() + Duration::from_secs(if is_error { 5 } else { 3 }),
        });
    }

    fn hide_to_tray(ctx: &Context) {
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
    }
}

impl eframe::App for GitNotiApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        // Intercept window Close (×) -> hide to system tray instead of quitting!
        if ctx.input(|i| i.viewport().close_requested())
            && !self.should_quit.load(Ordering::Relaxed)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            Self::hide_to_tray(ctx);
            return;
        }

        // Drain UI events from background tasks
        while let Ok(ev) = self.ui_rx.try_recv() {
            match ev {
                UiEvent::AuthSucceeded {
                    account,
                    saved_client_id,
                } => {
                    self.auth_form.in_progress = false;
                    self.auth_form.error_message = None;
                    self.auth_form.pat_input.clear();

                    let welcome = format!("Connected @{} ({})", account.username, account.domain);
                    {
                        let mut cfg = self.shared_config.lock().unwrap();
                        if let Some((dom, cid)) = saved_client_id {
                            cfg.saved_oauth_clients.insert(dom, cid);
                        }
                        cfg.accounts.retain(|a| {
                            !(a.domain == account.domain && a.user_id == account.user_id)
                        });
                        cfg.accounts.push(*account);
                        let _ = save_config(&cfg);
                    }
                    let _ = self.daemon_tx.send(DaemonCommand::ConfigUpdated);
                    let _ = self.daemon_tx.send(DaemonCommand::SyncNow);

                    self.view = ActiveView::Settings;
                    self.show_toast(format!("{} — Running in tray!", welcome), false);
                }
                UiEvent::AuthFailed(err) => {
                    self.auth_form.in_progress = false;
                    self.auth_form.status_message = None;
                    self.auth_form.error_message = Some(err);
                }
                UiEvent::ShowSettings => {
                    let has_accounts = !self.shared_config.lock().unwrap().accounts.is_empty();
                    self.view = if has_accounts {
                        ActiveView::Settings
                    } else {
                        ActiveView::Auth
                    };
                }
                UiEvent::Toast(msg, is_err) => {
                    self.show_toast(msg, is_err);
                }
            }
        }

        if let Some(toast) = &self.toast {
            if Instant::now() >= toast.expires_at {
                self.toast = None;
            }
        }

        let current_theme = self.shared_config.lock().unwrap().theme;
        if self.theme_applied != Some(current_theme) {
            apply_theme(ctx, current_theme);
            self.theme_applied = Some(current_theme);
        }

        let palette = Palette::for_theme(current_theme);

        if let Some(toast) = &self.toast {
            egui::TopBottomPanel::bottom("toast_bar")
                .frame(
                    egui::Frame::new()
                        .fill(if toast.is_error {
                            Color32::from_rgb(76, 29, 36)
                        } else {
                            palette.bg_elevated
                        })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if toast.is_error {
                                palette.danger
                            } else {
                                palette.border_subtle
                            },
                        ))
                        .inner_margin(Margin::symmetric(14, 7)),
                )
                .show(ctx, |ui| {
                    ui.label(
                        RichText::new(&toast.text)
                            .size(12.0)
                            .color(if toast.is_error {
                                palette.danger
                            } else {
                                palette.text_primary
                            }),
                    );
                });
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(palette.bg_canvas))
            .show(ctx, |ui| match self.view {
                ActiveView::Auth => {
                    let (can_cancel, saved_clients) = {
                        let cfg = self.shared_config.lock().unwrap();
                        (!cfg.accounts.is_empty(), cfg.saved_oauth_clients.clone())
                    };
                    let act = render_auth_view(
                        ui,
                        &mut self.auth_form,
                        &palette,
                        can_cancel,
                        &saved_clients,
                    );
                    match act {
                        AuthViewAction::None => {}
                        AuthViewAction::Cancel => {
                            self.view = ActiveView::Settings;
                        }
                        AuthViewAction::StartOAuth {
                            domain,
                            client_id,
                            client_secret,
                        } => {
                            self.auth_form.in_progress = true;
                            self.auth_form.error_message = None;
                            self.auth_form.status_message =
                                Some("Opened browser — waiting for GitLab authorization…".into());

                            let saved_pair = normalize_gitlab_domain(&domain)
                                .ok()
                                .map(|(_, norm)| (norm, client_id.trim().to_string()));
                            let tx = self.ui_tx.clone();
                            let ctx_clone = ctx.clone();

                            self.rt.spawn(async move {
                                match run_oauth_pkce_flow(
                                    &domain,
                                    &client_id,
                                    client_secret.as_deref(),
                                )
                                .await
                                {
                                    Ok(account) => {
                                        let _ = tx.send(UiEvent::AuthSucceeded {
                                            account: Box::new(account),
                                            saved_client_id: saved_pair,
                                        });
                                    }
                                    Err(e) => {
                                        let _ = tx.send(UiEvent::AuthFailed(e.to_string()));
                                    }
                                }
                                ctx_clone.request_repaint();
                            });
                        }
                        AuthViewAction::SubmitPat { domain, token } => {
                            self.auth_form.in_progress = true;
                            self.auth_form.error_message = None;
                            self.auth_form.status_message =
                                Some("Verifying token with GitLab…".into());
                            let tx = self.ui_tx.clone();
                            let ctx_clone = ctx.clone();

                            self.rt.spawn(async move {
                                match authenticate_with_pat(&domain, &token).await {
                                    Ok(account) => {
                                        let _ = tx.send(UiEvent::AuthSucceeded {
                                            account: Box::new(account),
                                            saved_client_id: None,
                                        });
                                    }
                                    Err(e) => {
                                        let _ = tx.send(UiEvent::AuthFailed(e.to_string()));
                                    }
                                }
                                ctx_clone.request_repaint();
                            });
                        }
                    }
                }
                ActiveView::Settings => {
                    let unread = self.unread_count.load(Ordering::Relaxed);
                    let act = {
                        let mut cfg = self.shared_config.lock().unwrap();
                        render_settings(ui, &mut cfg, unread, &palette)
                    };

                    if act.config_changed {
                        let cfg_clone = self.shared_config.lock().unwrap().clone();
                        if let Err(e) = save_config(&cfg_clone) {
                            self.show_toast(format!("Save error: {}", e), true);
                        }
                        let _ = self.daemon_tx.send(DaemonCommand::ConfigUpdated);
                    }
                    if let Some(rm_id) = act.remove_account {
                        let empty = {
                            let mut cfg = self.shared_config.lock().unwrap();
                            cfg.accounts.retain(|a| a.id != rm_id);
                            let _ = save_config(&cfg);
                            cfg.accounts.is_empty()
                        };
                        let _ = self.daemon_tx.send(DaemonCommand::SyncNow);
                        if empty {
                            self.view = ActiveView::Auth;
                        }
                    }
                    if act.add_account {
                        self.auth_form = AuthFormState::with_default_domain();
                        self.view = ActiveView::Auth;
                    }
                    if act.test_notification {
                        send_test_notification();
                        self.show_toast("Sent test OS notification!", false);
                    }
                    if act.sync_now {
                        let _ = self.daemon_tx.send(DaemonCommand::SyncNow);
                        self.show_toast("Syncing GitLab notifications…", false);
                    }
                    if act.hide_to_tray {
                        Self::hide_to_tray(ctx);
                    }
                    if act.quit_app {
                        self.should_quit.store(true, Ordering::Relaxed);
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                }
            });
    }
}

#[allow(clippy::too_many_arguments)]
async fn run_background_daemon(
    shared_config: Arc<Mutex<AppConfig>>,
    unread_count: Arc<AtomicUsize>,
    should_quit: Arc<AtomicBool>,
    tray_handle: Arc<TrayHandle>,
    egui_ctx: Context,
    ui_tx: std::sync::mpsc::Sender<UiEvent>,
    noti_tx: UnboundedSender<NotiAction>,
    mut daemon_rx: UnboundedReceiver<DaemonCommand>,
    mut tray_rx: UnboundedReceiver<TrayCommand>,
    mut noti_rx: UnboundedReceiver<NotiAction>,
) {
    let mut current_items: Vec<NotificationItem> = Vec::new();

    // Perform an initial sync right away if accounts exist
    sync_all_accounts(
        &shared_config,
        &unread_count,
        &tray_handle,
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
    // Consume the immediate first tick since we just synced
    ticker.tick().await;

    loop {
        tokio::select! {
            _ = ticker.tick() => {
                sync_all_accounts(
                    &shared_config,
                    &unread_count,
                    &tray_handle,
                    &noti_tx,
                    &mut current_items,
                ).await;
            }
            Some(cmd) = daemon_rx.recv() => {
                match cmd {
                    DaemonCommand::SyncNow => {
                        sync_all_accounts(
                            &shared_config,
                            &unread_count,
                            &tray_handle,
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
                        update_tray_from_items(&tray_handle, &unread_count, dnd, &current_items);
                    }
                }
            }
            Some(tray_cmd) = tray_rx.recv() => {
                match tray_cmd {
                    TrayCommand::OpenSettings => {
                        let _ = ui_tx.send(UiEvent::ShowSettings);
                        egui_ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                        egui_ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                        egui_ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                        egui_ctx.request_repaint();
                    }
                    TrayCommand::OpenUrl(url) => {
                        let _ = open::that(&url);
                    }
                    TrayCommand::RefreshNow => {
                        sync_all_accounts(
                            &shared_config,
                            &unread_count,
                            &tray_handle,
                            &noti_tx,
                            &mut current_items,
                        ).await;
                    }
                    TrayCommand::MarkAllDone => {
                        let accounts: Vec<Account> = {
                            let cfg = shared_config.lock().unwrap();
                            cfg.accounts.iter().filter(|a| a.enabled).cloned().collect()
                        };
                        for acc in accounts {
                            let client = GitLabClient::from_account(&acc);
                            let _ = client.mark_all_todos_done().await;
                        }
                        current_items.clear();
                        let dnd = shared_config.lock().unwrap().do_not_disturb;
                        update_tray_from_items(&tray_handle, &unread_count, dnd, &current_items);
                    }
                    TrayCommand::TestNotification => {
                        send_test_notification();
                    }
                    TrayCommand::ToggleDnd => {
                        let dnd = {
                            let mut cfg = shared_config.lock().unwrap();
                            cfg.do_not_disturb = !cfg.do_not_disturb;
                            let _ = save_config(&cfg);
                            cfg.do_not_disturb
                        };
                        update_tray_from_items(&tray_handle, &unread_count, dnd, &current_items);
                        egui_ctx.request_repaint();
                    }
                    TrayCommand::Quit => {
                        should_quit.store(true, Ordering::Relaxed);
                        egui_ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                        egui_ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        egui_ctx.request_repaint();
                        break;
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
                                let dnd = shared_config.lock().unwrap().do_not_disturb;
                                update_tray_from_items(&tray_handle, &unread_count, dnd, &current_items);
                                let _ = ui_tx.send(UiEvent::Toast("Marked as done".to_string(), false));
                                egui_ctx.request_repaint();
                            }
                        }
                    }
                }
            }
        }
    }
}

async fn sync_all_accounts(
    shared_config: &Arc<Mutex<AppConfig>>,
    unread_count: &Arc<AtomicUsize>,
    tray_handle: &Arc<TrayHandle>,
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
        update_tray_from_items(tray_handle, unread_count, dnd, current_items);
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

    // Sort newest first
    fetched.sort_by_key(|a| std::cmp::Reverse(a.todo.created_at));

    // Compare against persisted `notified_keys` so items that arrived while the PC was off
    // pop up immediately on next boot, while already-notified items are never duplicated.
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
        let fetched_keys: std::collections::HashSet<String> =
            fetched.iter().map(|i| i.key()).collect();

        if !cfg.has_seeded_initial_sync {
            // Very first baseline sync after install: record existing todos without flooding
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
            // Prune done/resolved keys only when all accounts synced cleanly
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
        new_items
    };

    if desktop_enabled && !dnd {
        for item in newly_arrived.iter().take(5) {
            send_desktop_notification(item, noti_tx.clone());
        }
    }

    *current_items = fetched;
    update_tray_from_items(tray_handle, unread_count, dnd, current_items);
}

fn update_tray_from_items(
    tray_handle: &TrayHandle,
    unread_count: &AtomicUsize,
    dnd: bool,
    items: &[NotificationItem],
) {
    unread_count.store(items.len(), Ordering::Relaxed);
    let entries: Vec<TrayNotificationEntry> = items
        .iter()
        .take(10)
        .map(|item| {
            let short_title = truncate_chars(item.title(), 44);
            TrayNotificationEntry {
                label: format!(
                    "[{}] {} · {}",
                    item.project_display(),
                    item.target_ref(),
                    short_title
                ),
                url: item.todo.target_url.clone(),
            }
        })
        .collect();
    tray_handle.update_state(items.len(), dnd, entries);
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let head: String = s.chars().take(max_chars.saturating_sub(1)).collect();
        format!("{}…", head)
    }
}
