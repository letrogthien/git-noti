use crate::config::AppConfig;
use crate::models::AppTheme;
use crate::ui::theme::{render_pill, Palette};
use egui::{Align, Button, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui};
use uuid::Uuid;

#[derive(Debug, Default)]
pub struct SettingsActions {
    pub hide_to_tray: bool,
    pub sync_now: bool,
    pub test_notification: bool,
    pub add_account: bool,
    pub remove_account: Option<Uuid>,
    pub config_changed: bool,
    pub quit_app: bool,
}

pub fn render_settings(
    ui: &mut Ui,
    config: &mut AppConfig,
    unread_count: usize,
    palette: &Palette,
) -> SettingsActions {
    let mut actions = SettingsActions::default();

    // Compact Top Bar
    egui::Frame::new()
        .fill(palette.bg_surface)
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("GitNoti")
                        .size(16.0)
                        .strong()
                        .color(palette.text_primary),
                );
                if unread_count > 0 {
                    render_pill(
                        ui,
                        &format!("{} unread", unread_count),
                        Color32::WHITE,
                        palette.accent,
                        10.5,
                    );
                } else {
                    render_pill(
                        ui,
                        "Running in background",
                        palette.success,
                        palette.bg_elevated,
                        10.5,
                    );
                }

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .add(
                            Button::new(
                                RichText::new("Hide to Tray")
                                    .size(11.5)
                                    .strong()
                                    .color(palette.text_primary),
                            )
                            .fill(palette.bg_elevated)
                            .stroke(Stroke::new(1.0_f32, palette.border_strong))
                            .corner_radius(CornerRadius::same(7)),
                        )
                        .on_hover_text("Hide this window and keep running in the system tray")
                        .clicked()
                    {
                        actions.hide_to_tray = true;
                    }
                });
            });
        });

    ui.separator();

    egui::ScrollArea::vertical().show(ui, |ui| {
        egui::Frame::new()
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                // Background Status Banner
                egui::Frame::new()
                    .fill(palette.accent_soft)
                    .stroke(Stroke::new(1.0_f32, palette.accent))
                    .corner_radius(CornerRadius::same(9))
                    .inner_margin(Margin::symmetric(12, 9))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(
                            RichText::new(
                                "Notifications are delivered directly to your OS Notification Center & System Tray.",
                            )
                            .size(12.0)
                            .strong()
                            .color(palette.text_primary),
                        );
                        ui.label(
                            RichText::new(
                                "Closing this window hides GitNoti to the tray. Click any OS notification or tray item to open GitLab directly.",
                            )
                            .size(11.0)
                            .color(palette.text_secondary),
                        );
                    });

                ui.add_space(10.0);

                // Section 1: Connected Accounts
                section_card(ui, "GitLab Accounts", palette, |ui| {
                    if config.accounts.is_empty() {
                        ui.label(
                            RichText::new("No accounts connected yet.")
                                .size(12.0)
                                .color(palette.text_muted),
                        );
                    } else {
                        for acc in &mut config.accounts {
                            egui::Frame::new()
                                .fill(palette.bg_elevated)
                                .stroke(Stroke::new(1.0_f32, palette.border_subtle))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(Margin::symmetric(10, 8))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        if ui.checkbox(&mut acc.enabled, "").changed() {
                                            actions.config_changed = true;
                                        }
                                        ui.vertical(|ui| {
                                            ui.horizontal(|ui| {
                                                ui.label(
                                                    RichText::new(format!("@{}", acc.username))
                                                        .size(13.0)
                                                        .strong()
                                                        .color(palette.text_primary),
                                                );
                                                render_pill(
                                                    ui,
                                                    if acc.is_oauth() { "OAuth" } else { "PAT" },
                                                    palette.info,
                                                    palette.mention_bg,
                                                    10.0,
                                                );
                                            });
                                            ui.label(
                                                RichText::new(&acc.domain)
                                                    .size(11.5)
                                                    .color(palette.text_muted),
                                            );
                                        });
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                if ui
                                                    .add(
                                                        Button::new(
                                                            RichText::new("Remove")
                                                                .size(11.0)
                                                                .color(palette.danger),
                                                        )
                                                        .fill(Color32::TRANSPARENT)
                                                        .stroke(Stroke::new(
                                                            1.0_f32,
                                                            palette.border_subtle,
                                                        )),
                                                    )
                                                    .clicked()
                                                {
                                                    actions.remove_account = Some(acc.id);
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(4.0);
                        }
                    }

                    ui.add_space(6.0);
                    if ui
                        .add(
                            Button::new(
                                RichText::new("+ Add GitLab Account")
                                    .size(12.5)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(palette.accent)
                            .corner_radius(CornerRadius::same(7)),
                        )
                        .clicked()
                    {
                        actions.add_account = true;
                    }
                });

                ui.add_space(10.0);

                // Section 2: Background Sync & OS Notifications
                section_card(ui, "OS Notifications & Sync", palette, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Check every:")
                                .size(12.5)
                                .color(palette.text_secondary),
                        );
                        for (secs, label) in
                            [(15, "15s"), (30, "30s"), (60, "1m"), (120, "2m"), (300, "5m")]
                        {
                            let active = config.poll_interval_secs == secs;
                            if ui.selectable_label(active, label).clicked() {
                                config.poll_interval_secs = secs;
                                actions.config_changed = true;
                            }
                        }
                    });

                    ui.add_space(6.0);
                    if ui
                        .checkbox(
                            &mut config.desktop_notifications,
                            "Push native OS notifications when new GitLab items arrive",
                        )
                        .changed()
                    {
                        actions.config_changed = true;
                    }
                    if ui
                        .checkbox(
                            &mut config.do_not_disturb,
                            "Do Not Disturb (pause OS popups while keeping tray synced)",
                        )
                        .changed()
                    {
                        actions.config_changed = true;
                    }

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("🔔 Test Notification").clicked() {
                            actions.test_notification = true;
                        }
                        if ui.button("↻ Sync Now").clicked() {
                            actions.sync_now = true;
                        }
                    });
                });

                ui.add_space(10.0);

                // Section 3: Appearance & Quit
                section_card(ui, "Appearance", palette, |ui| {
                    ui.horizontal(|ui| {
                        if ui
                            .selectable_label(config.theme == AppTheme::Dark, "Obsidian Dark")
                            .clicked()
                        {
                            config.theme = AppTheme::Dark;
                            actions.config_changed = true;
                        }
                        if ui
                            .selectable_label(config.theme == AppTheme::Light, "Porcelain Light")
                            .clicked()
                        {
                            config.theme = AppTheme::Light;
                            actions.config_changed = true;
                        }

                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui
                                .add(
                                    Button::new(
                                        RichText::new("Quit GitNoti")
                                            .size(11.5)
                                            .color(palette.danger),
                                    )
                                    .fill(Color32::TRANSPARENT)
                                    .stroke(Stroke::new(1.0_f32, palette.border_subtle)),
                                )
                                .clicked()
                            {
                                actions.quit_app = true;
                            }
                        });
                    });
                });
            });
    });

    actions
}

fn section_card(ui: &mut Ui, title: &str, palette: &Palette, body: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(palette.bg_surface)
        .stroke(Stroke::new(1.0_f32, palette.border_subtle))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(title)
                    .size(13.0)
                    .strong()
                    .color(palette.text_primary),
            );
            ui.add_space(6.0);
            body(ui);
        });
}
