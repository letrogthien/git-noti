use crate::models::{format_relative_time, NotificationItem, SnoozeDuration};
use crate::ui::theme::{project_badge_colors, render_pill, Palette};
use egui::{Align, Button, Color32, CornerRadius, Layout, Margin, RichText, Sense, Stroke, Ui};
use std::collections::HashSet;

#[derive(Debug, Default)]
pub struct ListAction {
    pub select_key: Option<String>,
    pub open_url: Option<String>,
    pub mark_done: Option<String>,
    pub toggle_pin: Option<String>,
    pub snooze: Option<(String, SnoozeDuration)>,
    pub copied_link: bool,
}

pub fn render_notification_list(
    ui: &mut Ui,
    items: &[&NotificationItem],
    selected_key: Option<&str>,
    pinned_keys: &HashSet<String>,
    palette: &Palette,
    is_dark: bool,
) -> ListAction {
    let mut action = ListAction::default();

    if items.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(72.0);
            ui.label(
                RichText::new("All caught up")
                    .size(16.0)
                    .strong()
                    .color(palette.text_primary),
            );
            ui.add_space(4.0);
            ui.label(
                RichText::new("No matching GitLab notifications right now.")
                    .size(12.5)
                    .color(palette.text_muted),
            );
        });
        return action;
    }

    egui::ScrollArea::vertical()
        .id_salt("main_notification_feed")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            egui::Frame::new()
                .inner_margin(Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    for item in items {
                        let key = item.key();
                        let is_selected = selected_key == Some(key.as_str());
                        let is_pinned = pinned_keys.contains(&key);

                        let card_bg = if is_selected {
                            palette.bg_selected
                        } else {
                            palette.bg_surface
                        };
                        let border_color = if is_selected {
                            palette.border_strong
                        } else {
                            palette.border_subtle
                        };

                        let mut button_clicked = false;

                        let card_resp = egui::Frame::new()
                            .fill(card_bg)
                            .stroke(Stroke::new(1.0_f32, border_color))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());

                                // Top micro-row: Project Badge · Target Ref · Reason · Pin · Relative Time
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 5.0;

                                    let (proj_fg, proj_bg) =
                                        project_badge_colors(item.project_display(), is_dark);
                                    render_pill(ui, item.project_display(), proj_fg, proj_bg, 10.5);

                                    ui.label(
                                        RichText::new(item.target_ref())
                                            .size(11.0)
                                            .strong()
                                            .color(palette.text_muted),
                                    );

                                    let reason = item.reason();
                                    let (r_fg, r_bg) = palette.reason_colors(reason, is_dark);
                                    render_pill(ui, reason.label(), r_fg, r_bg, 10.0);

                                    if is_pinned {
                                        render_pill(
                                            ui,
                                            "Pinned",
                                            palette.warning,
                                            Color32::from_rgba_premultiplied(251, 191, 36, 26),
                                            9.5,
                                        );
                                    }

                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.label(
                                            RichText::new(format_relative_time(
                                                item.todo.created_at,
                                            ))
                                            .size(11.0)
                                            .color(palette.text_muted),
                                        );
                                    });
                                });

                                ui.add_space(5.0);

                                // Title only (clickable to open directly in browser)
                                let title_resp = ui
                                    .add(
                                        egui::Label::new(
                                            RichText::new(item.title())
                                                .size(13.5)
                                                .strong()
                                                .color(palette.text_primary),
                                        )
                                        .wrap()
                                        .sense(Sense::click()),
                                    )
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text(&item.todo.target_url);

                                if title_resp.clicked() {
                                    action.select_key = Some(key.clone());
                                    action.open_url = Some(item.todo.target_url.clone());
                                    button_clicked = true;
                                }

                                ui.add_space(5.0);

                                // Bottom micro-row: Author · Domain + Compact Triage Actions
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "@{} · {}",
                                            item.todo.author.username, item.account_domain
                                        ))
                                        .size(11.0)
                                        .color(palette.text_muted),
                                    );

                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;

                                        if ui
                                            .add(quick_micro_btn("✓", palette, false))
                                            .on_hover_text("Mark done (d)")
                                            .clicked()
                                        {
                                            action.mark_done = Some(key.clone());
                                            button_clicked = true;
                                        }

                                        ui.menu_button(
                                            RichText::new("⏱")
                                                .size(11.0)
                                                .color(palette.text_secondary),
                                            |ui| {
                                                for dur in [
                                                    SnoozeDuration::FifteenMinutes,
                                                    SnoozeDuration::OneHour,
                                                    SnoozeDuration::ThreeHours,
                                                    SnoozeDuration::UntilTomorrow,
                                                ] {
                                                    if ui.button(dur.label()).clicked() {
                                                        action.snooze = Some((key.clone(), dur));
                                                        button_clicked = true;
                                                        ui.close_menu();
                                                    }
                                                }
                                            },
                                        );

                                        if ui
                                            .add(quick_micro_btn("★", palette, is_pinned))
                                            .on_hover_text(if is_pinned {
                                                "Unpin (p)"
                                            } else {
                                                "Pin to top (p)"
                                            })
                                            .clicked()
                                        {
                                            action.toggle_pin = Some(key.clone());
                                            button_clicked = true;
                                        }

                                        if ui
                                            .add(quick_micro_btn("⎘", palette, false))
                                            .on_hover_text("Copy direct link")
                                            .clicked()
                                        {
                                            ui.ctx().copy_text(item.todo.target_url.clone());
                                            action.copied_link = true;
                                            button_clicked = true;
                                        }

                                        if ui
                                            .add(quick_micro_btn("↗", palette, false))
                                            .on_hover_text("Open direct link in browser (o)")
                                            .clicked()
                                        {
                                            action.open_url = Some(item.todo.target_url.clone());
                                            button_clicked = true;
                                        }
                                    });
                                });
                            })
                            .response;

                        if !button_clicked
                            && ui
                                .interact(
                                    card_resp.rect,
                                    egui::Id::new(format!("card_sel_{}", key)),
                                    Sense::click(),
                                )
                                .clicked()
                        {
                            action.select_key = Some(key.clone());
                        }

                        // Subtle accent indicator bar on the left edge of the card
                        let reason_color = if is_pinned {
                            palette.warning
                        } else {
                            palette.reason_colors(item.reason(), is_dark).0
                        };
                        let bar_rect = egui::Rect::from_min_max(
                            egui::pos2(card_resp.rect.left() + 1.5, card_resp.rect.top() + 8.0),
                            egui::pos2(card_resp.rect.left() + 4.0, card_resp.rect.bottom() - 8.0),
                        );
                        ui.painter().rect_filled(bar_rect, 2.0, reason_color);

                        ui.add_space(7.0);
                    }
                });
        });

    action
}

fn quick_micro_btn<'a>(label: &'a str, palette: &Palette, active: bool) -> Button<'a> {
    Button::new(RichText::new(label).size(11.0).color(if active {
        palette.warning
    } else {
        palette.text_secondary
    }))
    .fill(palette.bg_elevated)
    .stroke(Stroke::new(1.0_f32, palette.border_subtle))
    .corner_radius(CornerRadius::same(5))
    .min_size(egui::vec2(22.0, 20.0))
}
