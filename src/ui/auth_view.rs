use crate::gitlab::auth::{OAUTH_REDIRECT_URI, OAUTH_SCOPES};
use crate::models::normalize_gitlab_domain;
use crate::ui::theme::Palette;
use egui::{Align, Button, Color32, CornerRadius, Layout, Margin, RichText, Stroke, TextEdit, Ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AuthTab {
    #[default]
    OAuth,
    PersonalToken,
}

#[derive(Debug, Default)]
pub struct AuthFormState {
    pub domain_input: String,
    pub tab: AuthTab,
    pub client_id: String,
    pub client_secret: String,
    pub show_advanced_secret: bool,
    pub pat_input: String,
    pub in_progress: bool,
    pub status_message: Option<String>,
    pub error_message: Option<String>,
}

impl AuthFormState {
    pub fn with_default_domain() -> Self {
        Self {
            domain_input: "gitlab.com".to_string(),
            ..Default::default()
        }
    }
}

pub enum AuthViewAction {
    None,
    StartOAuth {
        domain: String,
        client_id: String,
        client_secret: Option<String>,
    },
    SubmitPat {
        domain: String,
        token: String,
    },
    Cancel,
}

pub fn render_auth_view(
    ui: &mut Ui,
    form: &mut AuthFormState,
    palette: &Palette,
    can_cancel: bool,
    saved_clients: &std::collections::HashMap<String, String>,
) -> AuthViewAction {
    let mut action = AuthViewAction::None;

    egui::ScrollArea::vertical().show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space(18.0);

            // Brand header
            egui::Frame::new()
                .fill(palette.accent_soft)
                .stroke(Stroke::new(1.0_f32, palette.accent))
                .corner_radius(CornerRadius::same(14))
                .inner_margin(Margin::symmetric(14, 10))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("GitNoti")
                            .size(20.0)
                            .strong()
                            .color(palette.accent_text),
                    );
                });

            ui.add_space(10.0);
            ui.label(
                RichText::new("Connect your GitLab account")
                    .size(18.0)
                    .strong()
                    .color(palette.text_primary),
            );
            ui.label(
                RichText::new("Works with gitlab.com and self-hosted GitLab instances")
                    .size(12.5)
                    .color(palette.text_secondary),
            );

            ui.add_space(16.0);

            // Centered ergonomic card
            let card_width = (ui.available_width() - 28.0).clamp(320.0, 440.0);
            egui::Frame::new()
                .fill(palette.bg_surface)
                .stroke(Stroke::new(1.0_f32, palette.border_subtle))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::same(18))
                .show(ui, |ui| {
                    ui.set_width(card_width);
                    ui.with_layout(Layout::top_down(Align::LEFT), |ui| {
                        // STEP 1: Domain First!
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new("1. GitLab Domain")
                                    .size(13.0)
                                    .strong()
                                    .color(palette.text_primary),
                            );
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui
                                    .add(
                                        Button::new(
                                            RichText::new("gitlab.com")
                                                .size(11.0)
                                                .color(palette.text_secondary),
                                        )
                                        .fill(palette.bg_elevated)
                                        .corner_radius(CornerRadius::same(5)),
                                    )
                                    .clicked()
                                {
                                    form.domain_input = "gitlab.com".to_string();
                                    if let Some(cid) = saved_clients.get("gitlab.com") {
                                        form.client_id = cid.clone();
                                    }
                                }
                            });
                        });

                        ui.add_space(4.0);
                        let domain_resp = ui.add_sized(
                            [ui.available_width(), 32.0],
                            TextEdit::singleline(&mut form.domain_input)
                                .hint_text("gitlab.com or git.yourcompany.com")
                                .margin(Margin::symmetric(10, 7)),
                        );

                        // Auto-fill remembered Client ID when domain changes
                        if domain_resp.changed() {
                            if let Ok((_, norm_domain)) = normalize_gitlab_domain(&form.domain_input)
                            {
                                if let Some(cid) = saved_clients.get(&norm_domain) {
                                    if form.client_id.is_empty() {
                                        form.client_id = cid.clone();
                                    }
                                }
                            }
                        }

                        let normalized = normalize_gitlab_domain(&form.domain_input);
                        match &normalized {
                            Ok((base_url, _)) => {
                                ui.label(
                                    RichText::new(format!("Endpoint: {}", base_url))
                                        .size(11.0)
                                        .color(palette.text_muted),
                                );
                            }
                            Err(_) if !form.domain_input.trim().is_empty() => {
                                ui.label(
                                    RichText::new("Enter a valid hostname (e.g. gitlab.com)")
                                        .size(11.0)
                                        .color(palette.warning),
                                );
                            }
                            _ => {}
                        }

                        ui.add_space(12.0);
                        ui.separator();
                        ui.add_space(10.0);

                        // STEP 2: Auth Method Switcher
                        ui.label(
                            RichText::new("2. Authentication Method")
                                .size(13.0)
                                .strong()
                                .color(palette.text_primary),
                        );
                        ui.add_space(6.0);

                        ui.horizontal(|ui| {
                            let oauth_active = form.tab == AuthTab::OAuth;
                            let pat_active = form.tab == AuthTab::PersonalToken;

                            let oauth_btn = Button::new(
                                RichText::new("OAuth 2.0 (PKCE)")
                                    .size(12.0)
                                    .strong()
                                    .color(if oauth_active {
                                        palette.accent_text
                                    } else {
                                        palette.text_secondary
                                    }),
                            )
                            .fill(if oauth_active {
                                palette.accent_soft
                            } else {
                                palette.bg_elevated
                            })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if oauth_active {
                                    palette.accent
                                } else {
                                    palette.border_subtle
                                },
                            ));

                            let pat_btn = Button::new(
                                RichText::new("Personal Access Token")
                                    .size(12.0)
                                    .strong()
                                    .color(if pat_active {
                                        palette.accent_text
                                    } else {
                                        palette.text_secondary
                                    }),
                            )
                            .fill(if pat_active {
                                palette.accent_soft
                            } else {
                                palette.bg_elevated
                            })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if pat_active {
                                    palette.accent
                                } else {
                                    palette.border_subtle
                                },
                            ));

                            if ui.add(oauth_btn).clicked() {
                                form.tab = AuthTab::OAuth;
                                form.error_message = None;
                            }
                            if ui.add(pat_btn).clicked() {
                                form.tab = AuthTab::PersonalToken;
                                form.error_message = None;
                            }
                        });

                        ui.add_space(12.0);

                        match form.tab {
                            AuthTab::OAuth => {
                                // Quick helper card for registering OAuth App on self-hosted or gitlab.com
                                egui::Frame::new()
                                    .fill(palette.bg_elevated)
                                    .stroke(Stroke::new(1.0_f32, palette.border_subtle))
                                    .corner_radius(CornerRadius::same(8))
                                    .inner_margin(Margin::same(10))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            RichText::new("Quick OAuth App Setup (one-time per domain)")
                                                .size(11.5)
                                                .strong()
                                                .color(palette.text_primary),
                                        );
                                        ui.add_space(3.0);
                                        ui.label(
                                            RichText::new(format!(
                                                "Scopes: {} · Uncheck 'Confidential' for PKCE",
                                                OAUTH_SCOPES
                                            ))
                                            .size(11.0)
                                            .color(palette.text_secondary),
                                        );
                                        ui.add_space(5.0);

                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(OAUTH_REDIRECT_URI)
                                                    .monospace()
                                                    .size(10.5)
                                                    .color(palette.accent_text),
                                            );
                                            if ui
                                                .small_button("Copy URI")
                                                .on_hover_text("Copy Redirect URI to clipboard")
                                                .clicked()
                                            {
                                                ui.ctx().copy_text(OAUTH_REDIRECT_URI.to_string());
                                                form.status_message =
                                                    Some("Copied Redirect URI!".to_string());
                                            }
                                        });

                                        if let Ok((base_url, _)) = &normalized {
                                            ui.add_space(4.0);
                                            let apps_url =
                                                format!("{}/-/user_settings/applications", base_url);
                                            if ui
                                                .link(
                                                    RichText::new(
                                                        "Open GitLab Applications Settings ↗",
                                                    )
                                                    .size(11.5)
                                                    .color(palette.accent_text),
                                                )
                                                .clicked()
                                            {
                                                let _ = open::that(&apps_url);
                                            }
                                        }
                                    });

                                ui.add_space(10.0);

                                ui.label(
                                    RichText::new("Application ID (Client ID)")
                                        .size(12.0)
                                        .color(palette.text_secondary),
                                );
                                ui.add_sized(
                                    [ui.available_width(), 32.0],
                                    TextEdit::singleline(&mut form.client_id)
                                        .hint_text("Paste your GitLab OAuth Application ID")
                                        .margin(Margin::symmetric(10, 7)),
                                );

                                ui.add_space(4.0);
                                ui.checkbox(
                                    &mut form.show_advanced_secret,
                                    RichText::new("Confidential app (provide Client Secret)")
                                        .size(11.5)
                                        .color(palette.text_muted),
                                );

                                if form.show_advanced_secret {
                                    ui.add_sized(
                                        [ui.available_width(), 30.0],
                                        TextEdit::singleline(&mut form.client_secret)
                                            .password(true)
                                            .hint_text("Client Secret (optional)")
                                            .margin(Margin::symmetric(10, 6)),
                                    );
                                }

                                ui.add_space(14.0);

                                let ready = normalized.is_ok()
                                    && !form.client_id.trim().is_empty()
                                    && !form.in_progress;

                                let btn = Button::new(
                                    RichText::new(if form.in_progress {
                                        "Waiting for GitLab in browser…"
                                    } else {
                                        "Continue with GitLab OAuth ↗"
                                    })
                                    .size(13.5)
                                    .strong()
                                    .color(Color32::WHITE),
                                )
                                .fill(if ready {
                                    palette.accent
                                } else {
                                    palette.border_strong
                                })
                                .corner_radius(CornerRadius::same(8));

                                if ui
                                    .add_enabled(ready, btn)
                                    .on_disabled_hover_text("Enter domain and Application ID first")
                                    .clicked()
                                {
                                    action = AuthViewAction::StartOAuth {
                                        domain: form.domain_input.clone(),
                                        client_id: form.client_id.clone(),
                                        client_secret: if form.show_advanced_secret
                                            && !form.client_secret.trim().is_empty()
                                        {
                                            Some(form.client_secret.clone())
                                        } else {
                                            None
                                        },
                                    };
                                }
                            }
                            AuthTab::PersonalToken => {
                                if let Ok((base_url, _)) = &normalized {
                                    let pat_url = format!(
                                        "{}/-/user_settings/personal_access_tokens?name=GitNoti&scopes=api,read_user",
                                        base_url
                                    );
                                    if ui
                                        .link(
                                            RichText::new(
                                                "Create Personal Access Token on GitLab ↗",
                                            )
                                            .size(12.0)
                                            .color(palette.accent_text),
                                        )
                                        .clicked()
                                    {
                                        let _ = open::that(&pat_url);
                                    }
                                    ui.add_space(6.0);
                                }

                                ui.label(
                                    RichText::new("Personal Access Token (scopes: api, read_user)")
                                        .size(12.0)
                                        .color(palette.text_secondary),
                                );
                                let pat_resp = ui.add_sized(
                                    [ui.available_width(), 32.0],
                                    TextEdit::singleline(&mut form.pat_input)
                                        .password(true)
                                        .hint_text("glpat-xxxxxxxxxxxxxxxxxxxx")
                                        .margin(Margin::symmetric(10, 7)),
                                );

                                ui.add_space(12.0);
                                let ready = normalized.is_ok()
                                    && !form.pat_input.trim().is_empty()
                                    && !form.in_progress;

                                let submit_via_enter = ready
                                    && pat_resp.lost_focus()
                                    && ui.input(|i| i.key_pressed(egui::Key::Enter));

                                let btn = Button::new(
                                    RichText::new(if form.in_progress {
                                        "Connecting…"
                                    } else {
                                        "Connect Account"
                                    })
                                    .size(13.5)
                                    .strong()
                                    .color(Color32::WHITE),
                                )
                                .fill(if ready {
                                    palette.accent
                                } else {
                                    palette.border_strong
                                })
                                .corner_radius(CornerRadius::same(8));

                                if ui.add_enabled(ready, btn).clicked() || submit_via_enter {
                                    action = AuthViewAction::SubmitPat {
                                        domain: form.domain_input.clone(),
                                        token: form.pat_input.clone(),
                                    };
                                }
                            }
                        }

                        if form.in_progress {
                            ui.add_space(8.0);
                            ui.horizontal(|ui| {
                                ui.spinner();
                                ui.label(
                                    RichText::new(
                                        form.status_message
                                            .as_deref()
                                            .unwrap_or("Authenticating…"),
                                    )
                                    .size(12.0)
                                    .color(palette.text_secondary),
                                );
                            });
                        } else if let Some(msg) = &form.status_message {
                            ui.add_space(6.0);
                            ui.label(RichText::new(msg).size(11.5).color(palette.success));
                        }

                        if let Some(err) = &form.error_message {
                            ui.add_space(8.0);
                            egui::Frame::new()
                                .fill(Color32::from_rgba_premultiplied(248, 113, 113, 24))
                                .stroke(Stroke::new(1.0_f32, palette.danger))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::symmetric(10, 6))
                                .show(ui, |ui| {
                                    ui.label(RichText::new(err).size(11.5).color(palette.danger));
                                });
                        }

                        if can_cancel {
                            ui.add_space(10.0);
                            if ui.button("← Back to Notifications").clicked() {
                                action = AuthViewAction::Cancel;
                            }
                        }
                    });
                });

            ui.add_space(20.0);
        });
    });

    action
}
