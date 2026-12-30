use crate::config::AppConfig;
use crate::gitlab::auth::{authenticate_with_pat, refresh_oauth_token, run_oauth_pkce_flow};
use crate::gitlab::client::GitLabClient;
use crate::models::{
    format_relative_time, normalize_gitlab_domain, Account, AppTheme, FilterTab, GitLabDiscussion,
    GitLabUser, NotificationItem, SortOrder,
};
use crate::notify::send_desktop_notification;
use crate::storage::{load_config, save_config};
use crate::tray::{TrayCommand, TrayHandle};
use crate::ui::auth_view::{render_auth_view, AuthFormState, AuthViewAction};
use crate::ui::detail::ThreadViewState;
use crate::ui::header::render_header;
use crate::ui::list::render_notification_list;
use crate::ui::settings::render_settings;
use crate::ui::theme::{apply_theme, Palette};
use chrono::{DateTime, Utc};
use egui::{Color32, Context, Margin, RichText, Stroke};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};
use tokio::runtime::Runtime;
use uuid::Uuid;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveView {
    Feed,
    Auth,
    Settings,
}

enum AppEvent {
    AuthSucceeded {
        account: Box<Account>,
        saved_client_id: Option<(String, String)>,
    },
    AuthFailed(String),
    TodosFetched {
        items: Vec<NotificationItem>,
        refreshed_accounts: Vec<Account>,
        errors: Vec<String>,
    },
    TodoMarkedDone(Result<String, String>),
    AllMarkedDone(Result<(), String>),
    DiscussionsLoaded {
        key: String,
        result: Result<Vec<GitLabDiscussion>, String>,
    },
    MembersLoaded {
        account_id: Uuid,
        project_id: u64,
        members: Vec<GitLabUser>,
    },
    ReplySent {
        key: String,
        result: Result<(), String>,
    },
    MrApproved(Result<(), String>),
}

struct ToastMessage {
    text: String,
    is_error: bool,
    expires_at: Instant,
}

pub struct GitNotiApp {
    rt: Runtime,
    config: AppConfig,
    view: ActiveView,
    auth_form: AuthFormState,

    items: Vec<NotificationItem>,
    known_keys: HashSet<String>,
    has_completed_initial_sync: bool,

    is_syncing: bool,
    last_sync_at: Option<DateTime<Utc>>,
    next_poll_at: Instant,

    search_query: String,
    focus_search_next: bool,
    active_tab: FilterTab,
    selected_project: Option<String>,
    selected_key: Option<String>,
    expanded_key: Option<String>,

    threads: HashMap<String, ThreadViewState>,
    members_by_project: HashMap<(Uuid, u64), Vec<GitLabUser>>,

    toast: Option<ToastMessage>,
    theme_applied: Option<AppTheme>,

    ev_tx: Sender<AppEvent>,
    ev_rx: Receiver<AppEvent>,
    tray_rx: Receiver<TrayCommand>,
    tray_handle: TrayHandle,
}

impl GitNotiApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = load_config();
        apply_theme(&cc.egui_ctx, config.theme);

        let rt = Runtime::new().expect("Failed to initialize Tokio runtime");
        let (ev_tx, ev_rx) = mpsc::channel();
        let (tray_tx, tray_rx) = mpsc::channel();
        let tray_handle = TrayHandle::spawn(tray_tx);

        let initial_view = if config.accounts.is_empty() {
            ActiveView::Auth
        } else {
            ActiveView::Feed
        };

        let mut app = Self {
            rt,
            theme_applied: Some(config.theme),
            config,
            view: initial_view,
            auth_form: AuthFormState::with_default_domain(),
            items: Vec::new(),
            known_keys: HashSet::new(),
            has_completed_initial_sync: false,
            is_syncing: false,
            last_sync_at: None,
            next_poll_at: Instant::now() + Duration::from_secs(60),
            search_query: String::new(),
            focus_search_next: false,
            active_tab: FilterTab::All,
            selected_project: None,
            selected_key: None,
            expanded_key: None,
            threads: HashMap::new(),
            members_by_project: HashMap::new(),
            toast: None,
            ev_tx,
            ev_rx,
            tray_rx,
            tray_handle,
        };

        if !app.config.accounts.is_empty() {
            app.trigger_sync(&cc.egui_ctx);
        }
        app
    }

    fn persist_config(&mut self) {
        if let Err(e) = save_config(&self.config) {
            self.show_toast(format!("Could not save settings: {}", e), true);
        }
    }

    fn show_toast(&mut self, text: impl Into<String>, is_error: bool) {
        self.toast = Some(ToastMessage {
            text: text.into(),
            is_error,
            expires_at: Instant::now() + Duration::from_secs(if is_error { 5 } else { 3 }),
        });
    }

    fn trigger_sync(&mut self, ctx: &Context) {
        if self.is_syncing {
            return;
        }
        let enabled_accounts: Vec<Account> = self
            .config
            .accounts
            .iter()
            .filter(|a| a.enabled)
            .cloned()
            .collect();

        self.next_poll_at = Instant::now() + Duration::from_secs(self.config.poll_interval_secs);

        if enabled_accounts.is_empty() {
            self.items.clear();
            self.tray_handle.update_state(0, self.config.do_not_disturb);
            return;
        }

        self.is_syncing = true;
        let tx = self.ev_tx.clone();
        let ctx_clone = ctx.clone();

        self.rt.spawn(async move {
            let mut all_items = Vec::new();
            let mut refreshed = Vec::new();
            let mut errors = Vec::new();

            for mut acc in enabled_accounts {
                // Auto-refresh OAuth token if expiring soon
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
                            all_items.push(NotificationItem {
                                account_id: acc.id,
                                account_domain: acc.domain.clone(),
                                todo,
                            });
                        }
                    }
                    Err(e) => {
                        errors.push(format!("{} (@{}): {}", acc.domain, acc.username, e));
                    }
                }
            }

            let _ = tx.send(AppEvent::TodosFetched {
                items: all_items,
                refreshed_accounts: refreshed,
                errors,
            });
            ctx_clone.request_repaint();
        });
    }

    fn load_thread_for_key(&mut self, key: &str, ctx: &Context) {
        let Some(item) = self.items.iter().find(|i| i.key() == key).cloned() else {
            return;
        };
        let Some(account) = self
            .config
            .accounts
            .iter()
            .find(|a| a.id == item.account_id)
            .cloned()
        else {
            return;
        };

        let entry = self.threads.entry(key.to_string()).or_default();
        entry.loading = true;
        entry.error = None;

        let tx = self.ev_tx.clone();
        let ctx_clone = ctx.clone();
        let key_owned = key.to_string();
        let project_id = item.todo.project.id;
        let target_type = item.todo.target_type.clone();
        let target_iid = item.todo.target.iid;
        let need_members = !self
            .members_by_project
            .contains_key(&(account.id, project_id));

        self.rt.spawn(async move {
            let client = GitLabClient::from_account(&account);
            let res = client
                .list_discussions(project_id, &target_type, target_iid)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::DiscussionsLoaded {
                key: key_owned,
                result: res,
            });

            if need_members {
                if let Ok(members) = client.list_project_members(project_id).await {
                    let _ = tx.send(AppEvent::MembersLoaded {
                        account_id: account.id,
                        project_id,
                        members,
                    });
                }
            }
            ctx_clone.request_repaint();
        });
    }

    fn mark_done(&mut self, key: &str, ctx: &Context) {
        let Some(item) = self.items.iter().find(|i| i.key() == key).cloned() else {
            return;
        };
        let Some(account) = self
            .config
            .accounts
            .iter()
            .find(|a| a.id == item.account_id)
            .cloned()
        else {
            return;
        };

        // Optimistic UI removal
        self.items.retain(|i| i.key() != key);
        if self.expanded_key.as_deref() == Some(key) {
            self.expanded_key = None;
        }
        if self.selected_key.as_deref() == Some(key) {
            self.selected_key = None;
        }
        self.tray_handle
            .update_state(self.active_unread_count(), self.config.do_not_disturb);

        let tx = self.ev_tx.clone();
        let ctx_clone = ctx.clone();
        let key_owned = key.to_string();
        let todo_id = item.todo.id;

        self.rt.spawn(async move {
            let client = GitLabClient::from_account(&account);
            let res = client
                .mark_todo_done(todo_id)
                .await
                .map(|_| key_owned)
                .map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::TodoMarkedDone(res));
            ctx_clone.request_repaint();
        });
    }

    fn mark_all_done(&mut self, ctx: &Context) {
        let enabled_accounts: Vec<Account> = self
            .config
            .accounts
            .iter()
            .filter(|a| a.enabled)
            .cloned()
            .collect();
        if enabled_accounts.is_empty() {
            return;
        }

        self.items.clear();
        self.expanded_key = None;
        self.selected_key = None;
        self.tray_handle.update_state(0, self.config.do_not_disturb);

        let tx = self.ev_tx.clone();
        let ctx_clone = ctx.clone();
        self.rt.spawn(async move {
            let mut last_err = None;
            for acc in enabled_accounts {
                let client = GitLabClient::from_account(&acc);
                if let Err(e) = client.mark_all_todos_done().await {
                    last_err = Some(e.to_string());
                }
            }
            let res = match last_err {
                Some(e) => Err(e),
                None => Ok(()),
            };
            let _ = tx.send(AppEvent::AllMarkedDone(res));
            ctx_clone.request_repaint();
        });
    }

    fn send_reply(
        &mut self,
        key: &str,
        discussion_id: Option<String>,
        body: String,
        ctx: &Context,
    ) {
        let Some(item) = self.items.iter().find(|i| i.key() == key).cloned() else {
            return;
        };
        let Some(account) = self
            .config
            .accounts
            .iter()
            .find(|a| a.id == item.account_id)
            .cloned()
        else {
            return;
        };

        let entry = self.threads.entry(key.to_string()).or_default();
        entry.sending = true;
        entry.send_error = None;

        let tx = self.ev_tx.clone();
        let ctx_clone = ctx.clone();
        let key_owned = key.to_string();

        self.rt.spawn(async move {
            let client = GitLabClient::from_account(&account);
            let res = match discussion_id {
                Some(disc_id) => client
                    .reply_to_discussion(
                        item.todo.project.id,
                        &item.todo.target_type,
                        item.todo.target.iid,
                        &disc_id,
                        &body,
                    )
                    .await
                    .map(|_| ())
                    .map_err(|e| e.to_string()),
                None => client
                    .post_note(
                        item.todo.project.id,
                        &item.todo.target_type,
                        item.todo.target.iid,
                        &body,
                    )
                    .await
                    .map(|_| ())
                    .map_err(|e| e.to_string()),
            };
            let _ = tx.send(AppEvent::ReplySent {
                key: key_owned,
                result: res,
            });
            ctx_clone.request_repaint();
        });
    }

    fn approve_mr(&mut self, key: &str, ctx: &Context) {
        let Some(item) = self.items.iter().find(|i| i.key() == key).cloned() else {
            return;
        };
        let Some(account) = self
            .config
            .accounts
            .iter()
            .find(|a| a.id == item.account_id)
            .cloned()
        else {
            return;
        };

        let tx = self.ev_tx.clone();
        let ctx_clone = ctx.clone();

        self.rt.spawn(async move {
            let client = GitLabClient::from_account(&account);
            let res = client
                .approve_merge_request(item.todo.project.id, item.todo.target.iid)
                .await
                .map_err(|e| e.to_string());
            let _ = tx.send(AppEvent::MrApproved(res));
            ctx_clone.request_repaint();
        });
    }

    fn active_unread_count(&self) -> usize {
        self.items
            .iter()
            .filter(|i| !self.config.is_snoozed(&i.key()))
            .count()
    }

    fn process_events(&mut self, ctx: &Context) {
        while let Ok(ev) = self.ev_rx.try_recv() {
            match ev {
                AppEvent::AuthSucceeded {
                    account,
                    saved_client_id,
                } => {
                    self.auth_form.in_progress = false;
                    self.auth_form.error_message = None;
                    self.auth_form.pat_input.clear();

                    if let Some((dom, cid)) = saved_client_id {
                        self.config.saved_oauth_clients.insert(dom, cid);
                    }

                    // Replace existing account with same domain + user_id if re-authenticating
                    let account = *account;
                    self.config
                        .accounts
                        .retain(|a| !(a.domain == account.domain && a.user_id == account.user_id));
                    let welcome = format!("Connected @{} ({})", account.username, account.domain);
                    self.config.accounts.push(account);
                    self.persist_config();

                    self.view = ActiveView::Feed;
                    self.show_toast(welcome, false);
                    self.trigger_sync(ctx);
                }
                AppEvent::AuthFailed(err) => {
                    self.auth_form.in_progress = false;
                    self.auth_form.status_message = None;
                    self.auth_form.error_message = Some(err);
                }
                AppEvent::TodosFetched {
                    items,
                    refreshed_accounts,
                    errors,
                } => {
                    self.is_syncing = false;
                    self.last_sync_at = Some(Utc::now());

                    if !refreshed_accounts.is_empty() {
                        for updated in refreshed_accounts {
                            if let Some(slot) =
                                self.config.accounts.iter_mut().find(|a| a.id == updated.id)
                            {
                                *slot = updated;
                            }
                        }
                        self.persist_config();
                    }

                    // Detect newly arrived notifications (never spam on initial startup)
                    let mut newly_arrived = Vec::new();
                    for item in &items {
                        let key = item.key();
                        if self.has_completed_initial_sync
                            && !self.known_keys.contains(&key)
                            && !self.config.is_snoozed(&key)
                        {
                            newly_arrived.push(item.clone());
                        }
                        self.known_keys.insert(key);
                    }
                    self.has_completed_initial_sync = true;

                    if self.config.desktop_notifications && !self.config.do_not_disturb {
                        for new_item in newly_arrived.iter().take(4) {
                            send_desktop_notification(new_item);
                        }
                    }

                    self.items = items;
                    self.tray_handle
                        .update_state(self.active_unread_count(), self.config.do_not_disturb);

                    if let Some(first_err) = errors.first() {
                        self.show_toast(first_err.clone(), true);
                    }
                }
                AppEvent::TodoMarkedDone(res) => match res {
                    Ok(_) => self.show_toast("Marked as done", false),
                    Err(e) => {
                        self.show_toast(format!("Failed to mark done: {}", e), true);
                        self.trigger_sync(ctx);
                    }
                },
                AppEvent::AllMarkedDone(res) => match res {
                    Ok(()) => self.show_toast("All notifications marked as done", false),
                    Err(e) => {
                        self.show_toast(format!("Failed to mark all done: {}", e), true);
                        self.trigger_sync(ctx);
                    }
                },
                AppEvent::DiscussionsLoaded { key, result } => {
                    let entry = self.threads.entry(key).or_default();
                    entry.loading = false;
                    match result {
                        Ok(discs) => {
                            entry.discussions = discs;
                            entry.error = None;
                        }
                        Err(e) => entry.error = Some(e),
                    }
                }
                AppEvent::MembersLoaded {
                    account_id,
                    project_id,
                    members,
                } => {
                    self.members_by_project
                        .insert((account_id, project_id), members);
                }
                AppEvent::ReplySent { key, result } => {
                    let entry = self.threads.entry(key.clone()).or_default();
                    entry.sending = false;
                    match result {
                        Ok(()) => {
                            entry.reply_draft.clear();
                            entry.reply_to_discussion_id = None;
                            entry.reply_to_author = None;
                            entry.send_error = None;
                            self.show_toast("Reply posted to GitLab", false);
                            self.load_thread_for_key(&key, ctx);
                        }
                        Err(e) => {
                            entry.send_error = Some(format!("Failed to send: {}", e));
                        }
                    }
                }
                AppEvent::MrApproved(result) => match result {
                    Ok(()) => self.show_toast("Merge Request approved!", false),
                    Err(e) => self.show_toast(format!("Approve failed: {}", e), true),
                },
            }
        }

        // System tray commands
        while let Ok(cmd) = self.tray_rx.try_recv() {
            match cmd {
                TrayCommand::ShowWindow => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
                TrayCommand::RefreshNow => {
                    self.trigger_sync(ctx);
                }
                TrayCommand::ToggleDnd => {
                    self.config.do_not_disturb = !self.config.do_not_disturb;
                    self.persist_config();
                    self.tray_handle
                        .update_state(self.active_unread_count(), self.config.do_not_disturb);
                }
                TrayCommand::Quit => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }
    }

    fn handle_keyboard_shortcuts(&mut self, ctx: &Context, visible_keys: &[String]) {
        if self.view != ActiveView::Feed {
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !self.config.accounts.is_empty() {
                self.view = ActiveView::Feed;
            }
            return;
        }

        // Ctrl+R works anywhere
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::R)) {
            self.trigger_sync(ctx);
            return;
        }

        // Don't hijack single-letter keys while typing inside a text box
        if ctx.wants_keyboard_input() {
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                ctx.memory_mut(|m| m.surrender_focus(egui::Id::NULL));
            }
            return;
        }

        let nav_down =
            ctx.input(|i| i.key_pressed(egui::Key::J) || i.key_pressed(egui::Key::ArrowDown));
        let nav_up =
            ctx.input(|i| i.key_pressed(egui::Key::K) || i.key_pressed(egui::Key::ArrowUp));
        let open_key = ctx.input(|i| i.key_pressed(egui::Key::O));
        let done_key = ctx.input(|i| i.key_pressed(egui::Key::D));
        let pin_key = ctx.input(|i| i.key_pressed(egui::Key::P));
        let enter_key = ctx.input(|i| i.key_pressed(egui::Key::Enter));
        let slash_key = ctx.input(|i| i.key_pressed(egui::Key::Slash));
        let esc_key = ctx.input(|i| i.key_pressed(egui::Key::Escape));

        if slash_key {
            self.focus_search_next = true;
            return;
        }

        if esc_key {
            if self.expanded_key.is_some() {
                self.expanded_key = None;
            } else if !self.search_query.is_empty() {
                self.search_query.clear();
            }
            return;
        }

        if visible_keys.is_empty() {
            return;
        }

        let current_idx = self
            .selected_key
            .as_deref()
            .and_then(|k| visible_keys.iter().position(|vk| vk == k));

        if nav_down {
            let next = match current_idx {
                Some(idx) => (idx + 1).min(visible_keys.len() - 1),
                None => 0,
            };
            self.selected_key = Some(visible_keys[next].clone());
        } else if nav_up {
            let prev = match current_idx {
                Some(idx) => idx.saturating_sub(1),
                None => 0,
            };
            self.selected_key = Some(visible_keys[prev].clone());
        } else if let Some(sel) = self.selected_key.clone() {
            if enter_key {
                if self.expanded_key.as_deref() == Some(sel.as_str()) {
                    self.expanded_key = None;
                } else {
                    self.expanded_key = Some(sel.clone());
                    self.load_thread_for_key(&sel, ctx);
                }
            } else if open_key {
                if let Some(item) = self.items.iter().find(|i| i.key() == sel) {
                    let _ = open::that(&item.todo.target_url);
                }
            } else if done_key {
                self.mark_done(&sel, ctx);
            } else if pin_key {
                self.toggle_pin(&sel);
            }
        }
    }

    fn toggle_pin(&mut self, key: &str) {
        if self.config.pinned_keys.contains(key) {
            self.config.pinned_keys.remove(key);
        } else {
            self.config.pinned_keys.insert(key.to_string());
        }
        self.persist_config();
    }
}

impl eframe::App for GitNotiApp {
    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        // Apply theme if changed
        if self.theme_applied != Some(self.config.theme) {
            apply_theme(ctx, self.config.theme);
            self.theme_applied = Some(self.config.theme);
        }

        // Expire snoozed items & toasts
        if self.config.prune_expired_snoozes() {
            self.persist_config();
        }
        if let Some(toast) = &self.toast {
            if Instant::now() >= toast.expires_at {
                self.toast = None;
            }
        }

        // Background polling tick
        if !self.config.accounts.is_empty() && Instant::now() >= self.next_poll_at {
            self.trigger_sync(ctx);
        }

        self.process_events(ctx);

        // Keep periodic wakeups for background polling & tray commands
        ctx.request_repaint_after(Duration::from_secs(2));

        let palette = Palette::for_theme(self.config.theme);
        let is_dark = self.config.theme == AppTheme::Dark;

        // Bottom Toast Bar (when present)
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
                    let can_cancel = !self.config.accounts.is_empty();
                    let act = render_auth_view(
                        ui,
                        &mut self.auth_form,
                        &palette,
                        can_cancel,
                        &self.config.saved_oauth_clients,
                    );
                    match act {
                        AuthViewAction::None => {}
                        AuthViewAction::Cancel => {
                            self.view = ActiveView::Feed;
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
                            let tx = self.ev_tx.clone();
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
                                        let _ = tx.send(AppEvent::AuthSucceeded {
                                            account: Box::new(account),
                                            saved_client_id: saved_pair,
                                        });
                                    }
                                    Err(e) => {
                                        let _ = tx.send(AppEvent::AuthFailed(e.to_string()));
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
                            let tx = self.ev_tx.clone();
                            let ctx_clone = ctx.clone();

                            self.rt.spawn(async move {
                                match authenticate_with_pat(&domain, &token).await {
                                    Ok(account) => {
                                        let _ = tx.send(AppEvent::AuthSucceeded {
                                            account: Box::new(account),
                                            saved_client_id: None,
                                        });
                                    }
                                    Err(e) => {
                                        let _ = tx.send(AppEvent::AuthFailed(e.to_string()));
                                    }
                                }
                                ctx_clone.request_repaint();
                            });
                        }
                    }
                }
                ActiveView::Settings => {
                    let act = render_settings(ui, &mut self.config, &palette);
                    if act.config_changed {
                        self.persist_config();
                        self.tray_handle
                            .update_state(self.active_unread_count(), self.config.do_not_disturb);
                    }
                    if act.clear_snoozes {
                        self.config.snoozed_until.clear();
                        self.persist_config();
                        self.show_toast("Cleared all snoozed notifications", false);
                    }
                    if let Some(rm_id) = act.remove_account {
                        self.config.accounts.retain(|a| a.id != rm_id);
                        self.items.retain(|i| i.account_id != rm_id);
                        self.persist_config();
                        if self.config.accounts.is_empty() {
                            self.view = ActiveView::Auth;
                        }
                    }
                    if act.add_account {
                        self.auth_form = AuthFormState::with_default_domain();
                        self.view = ActiveView::Auth;
                    }
                    if act.close {
                        self.view = ActiveView::Feed;
                    }
                }
                ActiveView::Feed => {
                    // Build distinct project list + tab counts (excluding snoozed)
                    let mut project_set = BTreeSet::new();
                    let mut counts = [0usize; 5];
                    for item in &self.items {
                        let key = item.key();
                        if self.config.is_snoozed(&key) {
                            continue;
                        }
                        project_set.insert(item.project_display().to_string());
                        counts[0] += 1;
                        let r = item.reason();
                        if r == crate::models::NotificationReason::Assigned {
                            counts[1] += 1;
                        }
                        if r.is_mention() {
                            counts[2] += 1;
                        }
                        if r.is_review() {
                            counts[3] += 1;
                        }
                        if self.config.is_pinned(&key) {
                            counts[4] += 1;
                        }
                    }
                    let projects: Vec<String> = project_set.into_iter().collect();

                    let last_sync_label = self
                        .last_sync_at
                        .map(format_relative_time)
                        .unwrap_or_else(|| "never".to_string());

                    let focus_search = std::mem::take(&mut self.focus_search_next);
                    let mut sort_order = self.config.sort_order;

                    let header_act = render_header(
                        ui,
                        &palette,
                        self.config.theme,
                        counts[0],
                        counts,
                        self.is_syncing,
                        self.config.do_not_disturb,
                        &last_sync_label,
                        &mut self.search_query,
                        focus_search,
                        &mut self.active_tab,
                        &mut self.selected_project,
                        &projects,
                        &mut sort_order,
                    );

                    if sort_order != self.config.sort_order {
                        self.config.sort_order = sort_order;
                        self.persist_config();
                    }
                    if header_act.sync_now {
                        self.trigger_sync(ctx);
                    }
                    if header_act.toggle_dnd {
                        self.config.do_not_disturb = !self.config.do_not_disturb;
                        self.persist_config();
                        self.tray_handle
                            .update_state(counts[0], self.config.do_not_disturb);
                    }
                    if header_act.toggle_theme {
                        self.config.theme = match self.config.theme {
                            AppTheme::Dark => AppTheme::Light,
                            AppTheme::Light => AppTheme::Dark,
                        };
                        self.persist_config();
                    }
                    if header_act.open_settings {
                        self.view = ActiveView::Settings;
                    }
                    if header_act.mark_all_done {
                        self.mark_all_done(ctx);
                    }

                    // Filter & sort items
                    let q = self.search_query.trim().to_lowercase();
                    let mut visible: Vec<&NotificationItem> = self
                        .items
                        .iter()
                        .filter(|item| {
                            let key = item.key();
                            if self.config.is_snoozed(&key) {
                                return false;
                            }
                            if let Some(ref proj) = self.selected_project {
                                if item.project_display() != proj {
                                    return false;
                                }
                            }
                            match self.active_tab {
                                FilterTab::All => {}
                                FilterTab::Assigned => {
                                    if item.reason() != crate::models::NotificationReason::Assigned
                                    {
                                        return false;
                                    }
                                }
                                FilterTab::Mentioned => {
                                    if !item.reason().is_mention() {
                                        return false;
                                    }
                                }
                                FilterTab::Review => {
                                    if !item.reason().is_review() {
                                        return false;
                                    }
                                }
                                FilterTab::Pinned => {
                                    if !self.config.is_pinned(&key) {
                                        return false;
                                    }
                                }
                            }
                            if !q.is_empty() {
                                let matches_q = item.title().to_lowercase().contains(&q)
                                    || item.project_display().to_lowercase().contains(&q)
                                    || item.todo.author.username.to_lowercase().contains(&q)
                                    || item.todo.body.to_lowercase().contains(&q)
                                    || item.target_ref().to_lowercase().contains(&q);
                                if !matches_q {
                                    return false;
                                }
                            }
                            true
                        })
                        .collect();

                    // Pinned items always float gently to top, then sort by chosen order
                    visible.sort_by(|a, b| {
                        let a_pin = self.config.is_pinned(&a.key());
                        let b_pin = self.config.is_pinned(&b.key());
                        b_pin
                            .cmp(&a_pin)
                            .then_with(|| match self.config.sort_order {
                                SortOrder::NewestFirst => b.todo.created_at.cmp(&a.todo.created_at),
                                SortOrder::OldestFirst => a.todo.created_at.cmp(&b.todo.created_at),
                                SortOrder::ByProject => a
                                    .project_display()
                                    .cmp(b.project_display())
                                    .then_with(|| b.todo.created_at.cmp(&a.todo.created_at)),
                            })
                    });

                    let visible_keys: Vec<String> = visible.iter().map(|i| i.key()).collect();

                    let list_act = render_notification_list(
                        ui,
                        &visible,
                        self.selected_key.as_deref(),
                        self.expanded_key.as_deref(),
                        &self.config.pinned_keys,
                        &mut self.threads,
                        &self.members_by_project,
                        self.config.show_system_notes,
                        &palette,
                        is_dark,
                    );

                    // Handle list actions
                    if let Some(sel) = list_act.select_key {
                        self.selected_key = Some(sel);
                    }
                    if let Some(key) = list_act.toggle_expand {
                        if self.expanded_key.as_deref() == Some(key.as_str()) {
                            self.expanded_key = None;
                        } else {
                            self.expanded_key = Some(key.clone());
                            self.load_thread_for_key(&key, ctx);
                        }
                    }
                    if let Some(url) = list_act.open_url {
                        if let Err(e) = open::that(&url) {
                            self.show_toast(format!("Could not open browser: {}", e), true);
                        }
                    }
                    if let Some(key) = list_act.mark_done {
                        self.mark_done(&key, ctx);
                    }
                    if let Some(key) = list_act.toggle_pin {
                        self.toggle_pin(&key);
                    }
                    if let Some((key, dur)) = list_act.snooze {
                        self.config.snoozed_until.insert(key.clone(), dur.until());
                        if self.expanded_key.as_deref() == Some(key.as_str()) {
                            self.expanded_key = None;
                        }
                        self.persist_config();
                        self.tray_handle
                            .update_state(self.active_unread_count(), self.config.do_not_disturb);
                        self.show_toast(format!("Snoozed for {}", dur.label()), false);
                    }
                    if let Some(key) = list_act.approve_mr {
                        self.approve_mr(&key, ctx);
                    }
                    if let Some(key) = list_act.reload_thread {
                        self.load_thread_for_key(&key, ctx);
                    }
                    if let Some((key, disc_id, body)) = list_act.send_reply {
                        self.send_reply(&key, disc_id, body, ctx);
                    }
                    if list_act.copied_link {
                        self.show_toast("Direct link copied to clipboard", false);
                    }

                    // Process ergonomic keyboard shortcuts
                    self.handle_keyboard_shortcuts(ctx, &visible_keys);
                }
            });
    }
}
