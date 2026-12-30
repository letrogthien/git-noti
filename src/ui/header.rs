use crate::models::{AppTheme, FilterTab, SortOrder};
use crate::ui::theme::{render_pill, Palette};
use egui::{
    Align, Button, Color32, ComboBox, CornerRadius, Layout, Margin, RichText, Stroke, TextEdit, Ui,
};

#[derive(Debug, Default)]
pub struct HeaderActions {
    pub sync_now: bool,
    pub toggle_dnd: bool,
    pub toggle_theme: bool,
    pub open_settings: bool,
    pub mark_all_done: bool,
}

#[allow(clippy::too_many_arguments)]
pub fn render_header(
    ui: &mut Ui,
    palette: &Palette,
    theme: AppTheme,
    unread_count: usize,
    tab_counts: [usize; 5],
    is_syncing: bool,
    dnd: bool,
    last_sync_label: &str,
    search_query: &mut String,
    focus_search: bool,
    active_tab: &mut FilterTab,
    selected_project: &mut Option<String>,
    projects: &[String],
    sort_order: &mut SortOrder,
) -> HeaderActions {
    let mut actions = HeaderActions::default();

    // Top App Bar
    egui::Frame::new()
        .fill(palette.bg_surface)
        .inner_margin(Margin::symmetric(14, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                // Brand + Unread counter
                ui.label(
                    RichText::new("GitNoti")
                        .size(15.5)
                        .strong()
                        .color(palette.text_primary),
                );

                if unread_count > 0 {
                    render_pill(
                        ui,
                        &unread_count.to_string(),
                        Color32::WHITE,
                        palette.accent,
                        11.0,
                    );
                } else {
                    render_pill(ui, "0", palette.text_muted, palette.bg_elevated, 11.0);
                }

                if dnd {
                    render_pill(
                        ui,
                        "DND",
                        palette.warning,
                        Color32::from_rgba_premultiplied(251, 191, 36, 28),
                        10.5,
                    );
                }

                // Right-aligned ergonomic icon controls
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;

                    if ui
                        .add(icon_button("⚙", palette, false))
                        .on_hover_text("Settings & Accounts")
                        .clicked()
                    {
                        actions.open_settings = true;
                    }

                    let theme_icon = match theme {
                        AppTheme::Dark => "☀",
                        AppTheme::Light => "☾",
                    };
                    if ui
                        .add(icon_button(theme_icon, palette, false))
                        .on_hover_text("Switch Light / Dark theme")
                        .clicked()
                    {
                        actions.toggle_theme = true;
                    }

                    let dnd_icon = if dnd { "🔕" } else { "🔔" };
                    if ui
                        .add(icon_button(dnd_icon, palette, dnd))
                        .on_hover_text(if dnd {
                            "Do Not Disturb is ON (click to resume desktop alerts)"
                        } else {
                            "Pause desktop alerts (Do Not Disturb)"
                        })
                        .clicked()
                    {
                        actions.toggle_dnd = true;
                    }

                    if is_syncing {
                        ui.spinner();
                    } else if ui
                        .add(icon_button("↻", palette, false))
                        .on_hover_text(format!(
                            "Sync now (Ctrl+R) · Last sync: {}",
                            last_sync_label
                        ))
                        .clicked()
                    {
                        actions.sync_now = true;
                    }
                });
            });

            ui.add_space(8.0);

            // Search bar
            ui.horizontal(|ui| {
                let search_id = egui::Id::new("gitnoti_search_box");
                let resp = ui.add_sized(
                    [
                        ui.available_width() - if search_query.is_empty() { 0.0 } else { 28.0 },
                        28.0,
                    ],
                    TextEdit::singleline(search_query)
                        .id(search_id)
                        .hint_text("Search title, project, @author… (press /)")
                        .margin(Margin::symmetric(10, 5)),
                );
                if focus_search {
                    resp.request_focus();
                }
                if !search_query.is_empty()
                    && ui
                        .add(icon_button("✕", palette, false))
                        .on_hover_text("Clear search")
                        .clicked()
                {
                    search_query.clear();
                }
            });

            ui.add_space(8.0);

            // Segmented Filter Tabs
            let tabs = [
                (FilterTab::All, tab_counts[0]),
                (FilterTab::Assigned, tab_counts[1]),
                (FilterTab::Mentioned, tab_counts[2]),
                (FilterTab::Review, tab_counts[3]),
                (FilterTab::Pinned, tab_counts[4]),
            ];

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
                for (tab, count) in tabs {
                    let active = *active_tab == tab;
                    let label = if count > 0 {
                        format!("{} {}", tab.label(), count)
                    } else {
                        tab.label().to_string()
                    };
                    let btn =
                        Button::new(RichText::new(label).size(11.5).strong().color(if active {
                            palette.accent_text
                        } else {
                            palette.text_secondary
                        }))
                        .fill(if active {
                            palette.accent_soft
                        } else {
                            palette.bg_elevated
                        })
                        .stroke(Stroke::new(
                            1.0_f32,
                            if active {
                                palette.accent
                            } else {
                                palette.border_subtle
                            },
                        ))
                        .corner_radius(CornerRadius::same(7));

                    if ui.add(btn).clicked() {
                        *active_tab = tab;
                    }
                }
            });

            ui.add_space(6.0);

            // Project filter + Sort + Mark all done
            ui.horizontal(|ui| {
                let proj_label = selected_project.as_deref().unwrap_or("All Projects");
                ComboBox::from_id_salt("project_filter_combo")
                    .selected_text(
                        RichText::new(truncate_middle(proj_label, 24))
                            .size(11.5)
                            .color(palette.text_secondary),
                    )
                    .width(175.0)
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_label(selected_project.is_none(), "All Projects")
                            .clicked()
                        {
                            *selected_project = None;
                        }
                        for p in projects {
                            let is_sel = selected_project.as_deref() == Some(p.as_str());
                            if ui.selectable_label(is_sel, p).clicked() {
                                *selected_project = Some(p.clone());
                            }
                        }
                    });

                ComboBox::from_id_salt("sort_order_combo")
                    .selected_text(
                        RichText::new(sort_order.label())
                            .size(11.5)
                            .color(palette.text_secondary),
                    )
                    .width(82.0)
                    .show_ui(ui, |ui| {
                        for opt in [
                            SortOrder::NewestFirst,
                            SortOrder::OldestFirst,
                            SortOrder::ByProject,
                        ] {
                            ui.selectable_value(sort_order, opt, opt.label());
                        }
                    });

                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if unread_count > 0
                        && ui
                            .add(
                                Button::new(
                                    RichText::new("✓ Mark all")
                                        .size(11.0)
                                        .color(palette.text_secondary),
                                )
                                .fill(palette.bg_elevated)
                                .stroke(Stroke::new(1.0_f32, palette.border_subtle))
                                .corner_radius(CornerRadius::same(6)),
                            )
                            .on_hover_text("Mark all pending notifications as done")
                            .clicked()
                    {
                        actions.mark_all_done = true;
                    }
                });
            });
        });

    // Subtle divider line below header
    let rect = ui.available_rect_before_wrap();
    ui.painter().line_segment(
        [
            egui::pos2(rect.left(), rect.top()),
            egui::pos2(rect.right(), rect.top()),
        ],
        Stroke::new(1.0_f32, palette.border_subtle),
    );

    actions
}

fn icon_button<'a>(icon: &'a str, palette: &Palette, active: bool) -> Button<'a> {
    Button::new(RichText::new(icon).size(13.0).color(if active {
        palette.accent_text
    } else {
        palette.text_secondary
    }))
    .fill(if active {
        palette.accent_soft
    } else {
        palette.bg_elevated
    })
    .stroke(Stroke::new(
        1.0_f32,
        if active {
            palette.accent
        } else {
            palette.border_subtle
        },
    ))
    .corner_radius(CornerRadius::same(7))
    .min_size(egui::vec2(28.0, 26.0))
}

fn truncate_middle(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        return s.to_string();
    }
    let keep = max_chars.saturating_sub(1);
    let tail: String = s.chars().skip(count - keep).collect();
    format!("…{}", tail)
}
