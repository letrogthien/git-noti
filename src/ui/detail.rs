use crate::models::{
    active_mention_query, format_relative_time, GitLabDiscussion, GitLabUser, NotificationItem,
    SnoozeDuration,
};
use crate::ui::markdown::render_markdown;
use crate::ui::theme::{avatar_initials, render_pill, Palette};
use egui::{Align, Button, Color32, CornerRadius, Layout, Margin, RichText, Stroke, TextEdit, Ui};
use std::collections::HashSet;

#[derive(Debug, Default)]
pub struct ThreadViewState {
    pub loading: bool,
    pub error: Option<String>,
    pub discussions: Vec<GitLabDiscussion>,
    pub reply_draft: String,
    /// When Some(discussion_id), reply targets that specific discussion thread
    pub reply_to_discussion_id: Option<String>,
    pub reply_to_author: Option<String>,
    pub sending: bool,
    pub send_error: Option<String>,
}

#[derive(Debug, Default)]
pub struct DetailActions {
    pub open_in_browser: bool,
    pub mark_done: bool,
    pub toggle_pin: bool,
    pub snooze: Option<SnoozeDuration>,
    pub approve_mr: bool,
    pub reload_thread: bool,
    pub send_reply: Option<(Option<String>, String)>,
    pub copied_link: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn render_expanded_detail(
    ui: &mut Ui,
    item: &NotificationItem,
    thread: &mut ThreadViewState,
    project_members: &[GitLabUser],
    is_pinned: bool,
    show_system_notes: bool,
    palette: &Palette,
    is_dark: bool,
) -> DetailActions {
    let mut actions = DetailActions::default();

    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);

    // Action toolbar (Direct Open in Browser, Copy Link, Pin, Snooze, Approve MR, Mark Done)
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(6.0, 5.0);

        if ui
            .add(
                Button::new(
                    RichText::new("Open in Browser ↗")
                        .size(11.5)
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(palette.accent)
                .corner_radius(CornerRadius::same(6)),
            )
            .on_hover_text(&item.todo.target_url)
            .clicked()
        {
            actions.open_in_browser = true;
        }

        if ui
            .add(small_action_btn("Copy Link", palette))
            .on_hover_text("Copy direct notification URL")
            .clicked()
        {
            ui.ctx().copy_text(item.todo.target_url.clone());
            actions.copied_link = true;
        }

        if ui
            .add(small_action_btn(
                if is_pinned { "Unpin" } else { "Pin" },
                palette,
            ))
            .clicked()
        {
            actions.toggle_pin = true;
        }

        ui.menu_button(
            RichText::new("Snooze ▾")
                .size(11.5)
                .color(palette.text_secondary),
            |ui| {
                for dur in [
                    SnoozeDuration::FifteenMinutes,
                    SnoozeDuration::OneHour,
                    SnoozeDuration::ThreeHours,
                    SnoozeDuration::UntilTomorrow,
                ] {
                    if ui.button(dur.label()).clicked() {
                        actions.snooze = Some(dur);
                        ui.close_menu();
                    }
                }
            },
        );

        if item.todo.target_type == "MergeRequest"
            && ui
                .add(
                    Button::new(
                        RichText::new("Approve MR")
                            .size(11.5)
                            .color(palette.success),
                    )
                    .fill(palette.bg_elevated)
                    .stroke(Stroke::new(1.0_f32, palette.border_subtle))
                    .corner_radius(CornerRadius::same(6)),
                )
                .on_hover_text("Approve this Merge Request on GitLab")
                .clicked()
        {
            actions.approve_mr = true;
        }

        if ui
            .add(
                Button::new(
                    RichText::new("✓ Done")
                        .size(11.5)
                        .strong()
                        .color(palette.text_primary),
                )
                .fill(palette.bg_elevated)
                .stroke(Stroke::new(1.0_f32, palette.border_strong))
                .corner_radius(CornerRadius::same(6)),
            )
            .clicked()
        {
            actions.mark_done = true;
        }
    });

    // Metadata strip (MR branches / labels / state)
    let has_branches =
        item.todo.target.source_branch.is_some() && item.todo.target.target_branch.is_some();
    if has_branches || !item.todo.target.labels.is_empty() {
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(5.0, 4.0);
            if let (Some(src), Some(dst)) = (
                &item.todo.target.source_branch,
                &item.todo.target.target_branch,
            ) {
                render_pill(
                    ui,
                    &format!("{} → {}", src, dst),
                    palette.text_secondary,
                    palette.bg_code,
                    10.5,
                );
            }
            for label in item.todo.target.labels.iter().take(6) {
                render_pill(ui, label, palette.info, palette.mention_bg, 10.0);
            }
        });
    }

    // Notification excerpt (body from GitLab Todo)
    if !item.todo.body.trim().is_empty() && item.todo.body.trim() != item.title().trim() {
        ui.add_space(6.0);
        egui::Frame::new()
            .fill(palette.bg_elevated)
            .stroke(Stroke::new(1.0_f32, palette.border_subtle))
            .corner_radius(CornerRadius::same(7))
            .inner_margin(Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new("Notification Excerpt")
                        .size(10.5)
                        .strong()
                        .color(palette.text_muted),
                );
                ui.add_space(2.0);
                render_markdown(ui, item.todo.body.trim(), palette);
            });
    }

    // Comments / Discussions Section
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Comments & Activity")
                .size(12.0)
                .strong()
                .color(palette.text_secondary),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if !thread.loading && ui.small_button("↻ Reload").clicked() {
                actions.reload_thread = true;
            }
        });
    });

    ui.add_space(4.0);

    let target_note_id = item.target_note_id();

    if thread.loading {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(
                RichText::new("Loading comments from GitLab…")
                    .size(12.0)
                    .color(palette.text_muted),
            );
        });
    } else if let Some(err) = &thread.error {
        egui::Frame::new()
            .fill(palette.bg_elevated)
            .stroke(Stroke::new(1.0_f32, palette.border_subtle))
            .corner_radius(CornerRadius::same(7))
            .inner_margin(Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.label(RichText::new(err).size(11.5).color(palette.text_secondary));
            });
    } else {
        let visible_discussions: Vec<&GitLabDiscussion> = thread
            .discussions
            .iter()
            .filter(|d| d.notes.iter().any(|n| show_system_notes || !n.system))
            .collect();

        if visible_discussions.is_empty() {
            ui.label(
                RichText::new("No comments yet. Start the conversation below.")
                    .size(11.5)
                    .color(palette.text_muted),
            );
        } else {
            egui::ScrollArea::vertical()
                .id_salt(format!("thread_scroll_{}", item.key()))
                .max_height(260.0)
                .show(ui, |ui| {
                    for disc in visible_discussions {
                        let notes: Vec<_> = disc
                            .notes
                            .iter()
                            .filter(|n| show_system_notes || !n.system)
                            .collect();
                        if notes.is_empty() {
                            continue;
                        }

                        let contains_target = target_note_id
                            .map(|tid| notes.iter().any(|n| n.id == tid))
                            .unwrap_or(false);

                        egui::Frame::new()
                            .fill(palette.bg_canvas)
                            .stroke(Stroke::new(
                                if contains_target { 1.5_f32 } else { 1.0_f32 },
                                if contains_target {
                                    palette.highlight_border
                                } else {
                                    palette.border_subtle
                                },
                            ))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());

                                for (idx, note) in notes.iter().enumerate() {
                                    if idx > 0 {
                                        ui.add_space(4.0);
                                        ui.separator();
                                        ui.add_space(4.0);
                                    }

                                    let is_target_note = target_note_id == Some(note.id);
                                    ui.horizontal(|ui| {
                                        // Initials avatar chip
                                        let initials = avatar_initials(&note.author.name);
                                        render_pill(
                                            ui,
                                            &initials,
                                            palette.text_primary,
                                            palette.bg_elevated,
                                            10.0,
                                        );
                                        ui.label(
                                            RichText::new(&note.author.name)
                                                .size(12.0)
                                                .strong()
                                                .color(palette.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(format!("@{}", note.author.username))
                                                .size(11.0)
                                                .color(palette.text_muted),
                                        );
                                        if is_target_note {
                                            render_pill(
                                                ui,
                                                "Mentioned",
                                                Color32::WHITE,
                                                palette.accent,
                                                9.5,
                                            );
                                        }
                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(format_relative_time(
                                                        note.created_at,
                                                    ))
                                                    .size(10.5)
                                                    .color(palette.text_muted),
                                                );
                                            },
                                        );
                                    });

                                    ui.add_space(3.0);
                                    render_markdown(ui, &note.body, palette);
                                }

                                // Reply to this specific discussion thread + @mention author shortcut
                                if !disc.individual_note || !disc.notes.is_empty() {
                                    ui.add_space(4.0);
                                    ui.horizontal(|ui| {
                                        let first_author = notes
                                            .last()
                                            .map(|n| n.author.username.clone())
                                            .unwrap_or_default();
                                        if ui
                                            .add(
                                                Button::new(
                                                    RichText::new("↩ Reply to thread")
                                                        .size(10.5)
                                                        .color(palette.text_secondary),
                                                )
                                                .fill(Color32::TRANSPARENT)
                                                .stroke(Stroke::NONE),
                                            )
                                            .clicked()
                                        {
                                            thread.reply_to_discussion_id = Some(disc.id.clone());
                                            thread.reply_to_author = Some(first_author.clone());
                                            if thread.reply_draft.trim().is_empty()
                                                && !first_author.is_empty()
                                            {
                                                thread.reply_draft = format!("@{} ", first_author);
                                            }
                                        }
                                    });
                                }
                            });
                        ui.add_space(6.0);
                    }
                });
        }
    }

    // Inline Reply Composer (only for supported target types: Issue / MergeRequest)
    let supports_comments = matches!(item.todo.target_type.as_str(), "Issue" | "MergeRequest");
    if supports_comments {
        ui.add_space(8.0);
        egui::Frame::new()
            .fill(palette.bg_elevated)
            .stroke(Stroke::new(1.0_f32, palette.border_subtle))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());

                // Replying-to-thread banner
                if let Some(author) = thread.reply_to_author.clone() {
                    ui.horizontal(|ui| {
                        render_pill(
                            ui,
                            &format!("Replying to @{}'s thread", author),
                            palette.mention_fg,
                            palette.mention_bg,
                            10.5,
                        );
                        if ui
                            .small_button("✕")
                            .on_hover_text("Switch to new comment")
                            .clicked()
                        {
                            thread.reply_to_discussion_id = None;
                            thread.reply_to_author = None;
                        }
                    });
                    ui.add_space(4.0);
                }

                // Live @mention autocomplete candidates (thread participants + project members)
                let mention_candidates =
                    collect_mention_candidates(item, &thread.discussions, project_members);
                if let Some((at_pos, query)) = active_mention_query(&thread.reply_draft) {
                    let q_lower = query.to_lowercase();
                    let matches: Vec<&GitLabUser> = mention_candidates
                        .iter()
                        .filter(|u| {
                            q_lower.is_empty()
                                || u.username.to_lowercase().contains(&q_lower)
                                || u.name.to_lowercase().contains(&q_lower)
                        })
                        .take(5)
                        .collect();

                    if !matches.is_empty() {
                        let tab_pressed = ui.input(|i| i.key_pressed(egui::Key::Tab));
                        egui::Frame::new()
                            .fill(palette.bg_surface)
                            .stroke(Stroke::new(1.0_f32, palette.accent))
                            .corner_radius(CornerRadius::same(7))
                            .inner_margin(Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new("Mention someone (click or press Tab)")
                                        .size(10.0)
                                        .color(palette.text_muted),
                                );
                                ui.horizontal_wrapped(|ui| {
                                    for (i, user) in matches.iter().enumerate() {
                                        let label = format!("@{} ({})", user.username, user.name);
                                        let btn = Button::new(
                                            RichText::new(label)
                                                .size(11.0)
                                                .color(palette.mention_fg),
                                        )
                                        .fill(palette.mention_bg)
                                        .corner_radius(CornerRadius::same(5));

                                        if ui.add(btn).clicked() || (i == 0 && tab_pressed) {
                                            thread.reply_draft.truncate(at_pos);
                                            thread
                                                .reply_draft
                                                .push_str(&format!("@{} ", user.username));
                                        }
                                    }
                                });
                            });
                        ui.add_space(4.0);
                    }
                }

                let editor_resp = ui.add_sized(
                    [ui.available_width(), 64.0],
                    TextEdit::multiline(&mut thread.reply_draft)
                        .hint_text(
                            "Write a reply… Type @ to mention teammates (Ctrl+Enter to send)",
                        )
                        .margin(Margin::symmetric(8, 6)),
                );

                let ctrl_enter = editor_resp.has_focus()
                    && ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter));

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    // Quick @author mention button
                    if ui
                        .small_button(format!("@{}", item.todo.author.username))
                        .on_hover_text("Insert author mention")
                        .clicked()
                    {
                        if !thread.reply_draft.is_empty() && !thread.reply_draft.ends_with(' ') {
                            thread.reply_draft.push(' ');
                        }
                        thread
                            .reply_draft
                            .push_str(&format!("@{} ", item.todo.author.username));
                    }

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let can_send = !thread.reply_draft.trim().is_empty() && !thread.sending;
                        let send_btn = Button::new(
                            RichText::new(if thread.sending {
                                "Sending…"
                            } else {
                                "Send Reply"
                            })
                            .size(12.0)
                            .strong()
                            .color(Color32::WHITE),
                        )
                        .fill(if can_send {
                            palette.accent
                        } else if is_dark {
                            palette.border_subtle
                        } else {
                            palette.border_strong
                        })
                        .corner_radius(CornerRadius::same(6));

                        if ui.add_enabled(can_send, send_btn).clicked() || (can_send && ctrl_enter)
                        {
                            actions.send_reply = Some((
                                thread.reply_to_discussion_id.clone(),
                                thread.reply_draft.trim().to_string(),
                            ));
                        }
                    });
                });

                if let Some(err) = &thread.send_error {
                    ui.add_space(4.0);
                    ui.label(RichText::new(err).size(11.0).color(palette.danger));
                }
            });
    }

    actions
}

fn small_action_btn<'a>(label: &'a str, palette: &Palette) -> Button<'a> {
    Button::new(
        RichText::new(label)
            .size(11.5)
            .color(palette.text_secondary),
    )
    .fill(palette.bg_elevated)
    .stroke(Stroke::new(1.0_f32, palette.border_subtle))
    .corner_radius(CornerRadius::same(6))
}

fn collect_mention_candidates(
    item: &NotificationItem,
    discussions: &[GitLabDiscussion],
    project_members: &[GitLabUser],
) -> Vec<GitLabUser> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();

    let mut push_unique = |u: &GitLabUser| {
        if seen.insert(u.username.clone()) {
            out.push(u.clone());
        }
    };

    // Prioritize todo author and recent thread participants first
    push_unique(&item.todo.author);
    for d in discussions {
        for n in &d.notes {
            if !n.system {
                push_unique(&n.author);
            }
        }
    }
    for m in project_members {
        push_unique(m);
    }
    out
}
