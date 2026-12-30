use crate::models::{format_relative_time, GitLabUser, NotificationItem, SnoozeDuration};
use crate::ui::detail::{render_expanded_detail, ThreadViewState};
use crate::ui::theme::{project_badge_colors, render_pill, Palette};
use egui::{Align, Button, Color32, CornerRadius, Layout, Margin, RichText, Sense, Stroke, Ui};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Default)]
pub struct ListAction {
    pub toggle_expand: Option<String>,
    pub select_key: Option<String>,
    pub open_url: Option<String>,
    pub mark_done: Option<String>,
    pub toggle_pin: Option<String>,
    pub snooze: Option<(String, SnoozeDuration)>,
    pub approve_mr: Option<String>,
    pub reload_thread: Option<String>,
    pub send_reply: Option<(String, Option<String>, String)>,
    pub copied_link: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn render_notification_list(
    ui: &mut Ui,
    items: &[&NotificationItem],
    selected_key: Option<&str>,
    expanded_key: Option<&str>,
    pinned_keys: &HashSet<String>,
    threads: &mut HashMap<String, ThreadViewState>,
    members_by_project: &HashMap<(uuid::Uuid, u64), Vec<GitLabUser>>,
    show_system_notes: bool,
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
                        let is_expanded = expanded_key == Some(key.as_str());
                        let is_pinned = pinned_keys.contains(&key);

                        let card_bg = if is_expanded || is_selected {
                            palette.bg_selected
                        } else {
                            palette.bg_surface
                        };
                        let border_color = if is_expanded {
                            palette.accent
                        } else if is_selected {
                            palette.border_strong
                        } else {
                            palette.border_subtle
                        };

                        let card_resp = egui::Frame::new()
                            .fill(card_bg)
                            .stroke(Stroke::new(1.0_f32, border_color))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());

                                // Compact Header Row (always visible):
                                // Project Badge · #iid / !iid · Reason Pill · (Pin) · Relative Time + Quick Hover Actions
                                let header_resp = ui
                                    .vertical(|ui| {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 5.0;

                                            // Project badge (deterministic color per project!)
                                            let (proj_fg, proj_bg) = project_badge_colors(
                                                item.project_display(),
                                                is_dark,
                                            );
                                            render_pill(
                                                ui,
                                                item.project_display(),
                                                proj_fg,
                                                proj_bg,
                                                10.5,
                                            );

                                            // Target ref (#412 / !865)
                                            ui.label(
                                                RichText::new(item.target_ref())
                                                    .size(11.0)
                                                    .strong()
                                                    .color(palette.text_muted),
                                            );

                                            // Reason pill (Assigned / Mentioned / Review / Pipeline)
                                            let reason = item.reason();
                                            let (r_fg, r_bg) =
                                                palette.reason_colors(reason, is_dark);
                                            render_pill(ui, reason.label(), r_fg, r_bg, 10.0);

                                            if is_pinned {
                                                render_pill(
                                                    ui,
                                                    "Pinned",
                                                    palette.warning,
                                                    Color32::from_rgba_premultiplied(
                                                        251, 191, 36, 26,
                                                    ),
                                                    9.5,
                                                );
                                            }

                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    ui.label(
                                                        RichText::new(format_relative_time(
                                                            item.todo.created_at,
                                                        ))
                                                        .size(11.0)
                                                        .color(palette.text_muted),
                                                    );
                                                },
                                            );
                                        });

                                        ui.add_space(5.0);

                                        // Main Title + Quick Actions
                                        ui.horizontal(|ui| {
                                            let chevron = if is_expanded { "▾" } else { "▸" };
                                            ui.label(
                                                RichText::new(chevron)
                                                    .size(12.0)
                                                    .color(palette.text_muted),
                                            );

                                            let title_label = egui::Label::new(
                                                RichText::new(item.title())
                                                    .size(13.5)
                                                    .strong()
                                                    .color(palette.text_primary),
                                            )
                                            .wrap();
                                            ui.add(title_label);
                                        });

                                        ui.add_space(3.0);

                                        // Subtle author + domain + quick buttons row
                                        ui.horizontal(|ui| {
                                            ui.label(
                                                RichText::new(format!(
                                                    "@{} · {}",
                                                    item.todo.author.username, item.account_domain
                                                ))
                                                .size(11.0)
                                                .color(palette.text_muted),
                                            );

                                            ui.with_layout(
                                                Layout::right_to_left(Align::Center),
                                                |ui| {
                                                    ui.spacing_mut().item_spacing.x = 4.0;
                                                    if !is_expanded {
                                                        if ui
                                                            .add(quick_micro_btn("✓", palette))
                                                            .on_hover_text("Mark done (d)")
                                                            .clicked()
                                                        {
                                                            action.mark_done = Some(key.clone());
                                                        }
                                                        if ui
                                                            .add(quick_micro_btn("↗", palette))
                                                            .on_hover_text("Open in browser (o)")
                                                            .clicked()
                                                        {
                                                            action.open_url =
                                                                Some(item.todo.target_url.clone());
                                                        }
                                                    }
                                                },
                                            );
                                        });
                                    })
                                    .response;

                                let clicked_header = ui
                                    .interact(
                                        header_resp.rect,
                                        egui::Id::new(format!("card_hit_{}", key)),
                                        Sense::click(),
                                    )
                                    .clicked();

                                if clicked_header
                                    && action.mark_done.is_none()
                                    && action.open_url.is_none()
                                {
                                    action.select_key = Some(key.clone());
                                    action.toggle_expand = Some(key.clone());
                                }

                                // Expanded Inline Detail Panel
                                if is_expanded {
                                    let thread_state = threads.entry(key.clone()).or_default();
                                    let members = members_by_project
                                        .get(&(item.account_id, item.todo.project.id))
                                        .map(Vec::as_slice)
                                        .unwrap_or(&[]);

                                    let detail_act = render_expanded_detail(
                                        ui,
                                        item,
                                        thread_state,
                                        members,
                                        is_pinned,
                                        show_system_notes,
                                        palette,
                                        is_dark,
                                    );

                                    if detail_act.open_in_browser {
                                        action.open_url = Some(item.todo.target_url.clone());
                                    }
                                    if detail_act.mark_done {
                                        action.mark_done = Some(key.clone());
                                    }
                                    if detail_act.toggle_pin {
                                        action.toggle_pin = Some(key.clone());
                                    }
                                    if let Some(dur) = detail_act.snooze {
                                        action.snooze = Some((key.clone(), dur));
                                    }
                                    if detail_act.approve_mr {
                                        action.approve_mr = Some(key.clone());
                                    }
                                    if detail_act.reload_thread {
                                        action.reload_thread = Some(key.clone());
                                    }
                                    if let Some((disc_id, body)) = detail_act.send_reply {
                                        action.send_reply = Some((key.clone(), disc_id, body));
                                    }
                                    if detail_act.copied_link {
                                        action.copied_link = true;
                                    }
                                }
                            })
                            .response;

                        // Subtle accent indicator bar on the left edge of the card
                        let reason_color = if is_pinned {
                            palette.warning
                        } else {
                            palette.reason_colors(item.reason(), is_dark).0
                        };
                        let bar_rect = egui::Rect::from_min_max(
                            egui::pos2(card_resp.rect.left() + 1.5, card_resp.rect.top() + 8.0),
                            egui::pos2(
                                card_resp.rect.left() + 4.0,
                                (card_resp.rect.top() + 44.0).min(card_resp.rect.bottom() - 8.0),
                            ),
                        );
                        ui.painter().rect_filled(bar_rect, 2.0, reason_color);

                        ui.add_space(7.0);
                    }
                });
        });

    action
}

fn quick_micro_btn<'a>(label: &'a str, palette: &Palette) -> Button<'a> {
    Button::new(
        RichText::new(label)
            .size(11.0)
            .color(palette.text_secondary),
    )
    .fill(palette.bg_elevated)
    .stroke(Stroke::new(1.0_f32, palette.border_subtle))
    .corner_radius(CornerRadius::same(5))
    .min_size(egui::vec2(22.0, 20.0))
}
