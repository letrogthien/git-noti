use crate::config::AppConfig;
use crate::models::AppTheme;
use crate::ui::theme::{render_pill, Palette};
use egui::{Align, Button, Color32, CornerRadius, Layout, Margin, RichText, Stroke, Ui};
use uuid::Uuid;

#[derive(Debug, Default)]
pub struct SettingsActions {
    pub close: bool,
    pub add_account: bool,
    pub remove_account: Option<Uuid>,
    pub config_changed: bool,
    pub clear_snoozes: bool,
}

pub fn render_settings(ui: &mut Ui, config: &mut AppConfig, palette: &Palette) -> SettingsActions {
    let mut actions = SettingsActions::default();

    // Top bar
    egui::Frame::new()
        .fill(palette.bg_surface)
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                if ui.button("← Back").clicked() {
                    actions.close = true;
                }
                ui.label(
                    RichText::new("Settings")
                        .size(15.5)
                        .strong()
                        .color(palette.text_primary),
                );
            });
        });

    ui.separator();

    egui::ScrollArea::vertical().show(ui, |ui| {
        egui::Frame::new()
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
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

                // Section 2: Sync & Notifications
                section_card(ui, "Sync & Notifications", palette, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new("Polling interval:")
                                .size(12.5)
                                .color(palette.text_secondary),
                        );
                        for (secs, label) in [(30, "30s"), (60, "1m"), (120, "2m"), (300, "5m")] {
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
                            "Show native desktop notifications for new items",
                        )
                        .changed()
                    {
                        actions.config_changed = true;
                    }
                    if ui
                        .checkbox(
                            &mut config.do_not_disturb,
                            "Do Not Disturb (pause desktop popups)",
                        )
                        .changed()
                    {
                        actions.config_changed = true;
                    }
                    if ui
                        .checkbox(
                            &mut config.show_system_notes,
                            "Show GitLab system events in comment threads",
                        )
                        .changed()
                    {
                        actions.config_changed = true;
                    }

                    if !config.snoozed_until.is_empty() {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(format!(
                                    "{} snoozed notification(s)",
                                    config.snoozed_until.len()
                                ))
                                .size(12.0)
                                .color(palette.text_muted),
                            );
                            if ui.small_button("Unsnooze all").clicked() {
                                actions.clear_snoozes = true;
                            }
                        });
                    }
                });

                ui.add_space(10.0);

                // Section 3: Appearance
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
                    });
                });

                ui.add_space(10.0);

                // Section 4: Keyboard Shortcuts
                section_card(ui, "Keyboard Shortcuts", palette, |ui| {
                    let shortcuts = [
                        ("j / k  or  ↑ / ↓", "Navigate notifications"),
                        ("Enter", "Expand / collapse selected notification"),
                        ("o", "Open in browser (direct mention link)"),
                        ("d", "Mark selected notification as done"),
                        ("p", "Pin / unpin selected notification"),
                        ("/", "Focus search bar"),
                        ("Ctrl + R", "Sync notifications now"),
                        ("Ctrl + Enter", "Send reply in composer"),
                        ("Esc", "Collapse / clear search"),
                    ];
                    for (key, desc) in shortcuts {
                        ui.horizontal(|ui| {
                            render_pill(ui, key, palette.accent_text, palette.bg_elevated, 10.5);
                            ui.label(RichText::new(desc).size(12.0).color(palette.text_secondary));
                        });
                    }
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
