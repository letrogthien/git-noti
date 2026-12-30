use crate::models::{AppTheme, NotificationReason};
use egui::{Color32, Context, CornerRadius, FontId, Margin, Stroke, Style, Visuals};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub bg_canvas: Color32,
    pub bg_surface: Color32,
    pub bg_elevated: Color32,
    pub bg_hover: Color32,
    pub bg_selected: Color32,
    pub bg_input: Color32,
    pub bg_code: Color32,
    pub border_subtle: Color32,
    pub border_strong: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub accent_text: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub info: Color32,
    pub mention_bg: Color32,
    pub mention_fg: Color32,
    pub highlight_border: Color32,
}

impl Palette {
    pub fn for_theme(theme: AppTheme) -> Self {
        match theme {
            AppTheme::Dark => Self::dark(),
            AppTheme::Light => Self::light(),
        }
    }

    /// Obsidian Dark — calm, high-contrast, inspired by Linear & Catppuccin Mocha
    pub fn dark() -> Self {
        Self {
            bg_canvas: Color32::from_rgb(17, 18, 25),         // #111219
            bg_surface: Color32::from_rgb(24, 26, 36),        // #181A24
            bg_elevated: Color32::from_rgb(31, 34, 47),       // #1F222F
            bg_hover: Color32::from_rgb(36, 40, 56),          // #242838
            bg_selected: Color32::from_rgb(40, 44, 62),       // #282C3E
            bg_input: Color32::from_rgb(20, 22, 31),          // #14161F
            bg_code: Color32::from_rgb(15, 16, 23),           // #0F1017
            border_subtle: Color32::from_rgb(42, 46, 63),     // #2A2E3F
            border_strong: Color32::from_rgb(63, 69, 94),     // #3F455E
            text_primary: Color32::from_rgb(233, 236, 246),   // #E9ECF6
            text_secondary: Color32::from_rgb(166, 174, 198), // #A6AEC6
            text_muted: Color32::from_rgb(112, 120, 145),     // #707891
            accent: Color32::from_rgb(252, 109, 38),          // #FC6D26 (GitLab Orange)
            accent_soft: Color32::from_rgba_premultiplied(252, 109, 38, 34),
            accent_text: Color32::from_rgb(255, 146, 92),
            success: Color32::from_rgb(74, 222, 128),
            warning: Color32::from_rgb(251, 191, 36),
            danger: Color32::from_rgb(248, 113, 113),
            info: Color32::from_rgb(129, 140, 248),
            mention_bg: Color32::from_rgba_premultiplied(129, 140, 248, 38),
            mention_fg: Color32::from_rgb(165, 180, 252),
            highlight_border: Color32::from_rgb(252, 109, 38),
        }
    }

    /// Porcelain Light — crisp, airy, low-glare daylight theme
    pub fn light() -> Self {
        Self {
            bg_canvas: Color32::from_rgb(245, 246, 250),   // #F5F6FA
            bg_surface: Color32::from_rgb(255, 255, 255),  // #FFFFFF
            bg_elevated: Color32::from_rgb(248, 249, 252), // #F8F9FC
            bg_hover: Color32::from_rgb(239, 242, 249),    // #EFF2F9
            bg_selected: Color32::from_rgb(233, 238, 250), // #E9EEFA
            bg_input: Color32::from_rgb(255, 255, 255),
            bg_code: Color32::from_rgb(241, 243, 248),
            border_subtle: Color32::from_rgb(225, 229, 238),
            border_strong: Color32::from_rgb(198, 204, 218),
            text_primary: Color32::from_rgb(23, 27, 38),
            text_secondary: Color32::from_rgb(76, 85, 106),
            text_muted: Color32::from_rgb(126, 136, 158),
            accent: Color32::from_rgb(226, 67, 41),
            accent_soft: Color32::from_rgba_premultiplied(226, 67, 41, 24),
            accent_text: Color32::from_rgb(199, 55, 31),
            success: Color32::from_rgb(22, 163, 74),
            warning: Color32::from_rgb(217, 119, 6),
            danger: Color32::from_rgb(220, 38, 38),
            info: Color32::from_rgb(79, 70, 229),
            mention_bg: Color32::from_rgba_premultiplied(79, 70, 229, 22),
            mention_fg: Color32::from_rgb(67, 56, 202),
            highlight_border: Color32::from_rgb(226, 67, 41),
        }
    }

    pub fn reason_colors(&self, reason: NotificationReason, is_dark: bool) -> (Color32, Color32) {
        let (fg, bg_dark, bg_light) = match reason {
            NotificationReason::Assigned => (
                if is_dark {
                    Color32::from_rgb(110, 231, 183)
                } else {
                    Color32::from_rgb(4, 120, 87)
                },
                Color32::from_rgb(20, 52, 43),
                Color32::from_rgb(209, 250, 229),
            ),
            NotificationReason::Mentioned | NotificationReason::DirectlyAddressed => (
                if is_dark {
                    Color32::from_rgb(165, 180, 252)
                } else {
                    Color32::from_rgb(67, 56, 202)
                },
                Color32::from_rgb(35, 37, 68),
                Color32::from_rgb(224, 231, 255),
            ),
            NotificationReason::ReviewRequested | NotificationReason::ApprovalRequired => (
                if is_dark {
                    Color32::from_rgb(252, 211, 77)
                } else {
                    Color32::from_rgb(180, 83, 9)
                },
                Color32::from_rgb(56, 44, 22),
                Color32::from_rgb(254, 243, 199),
            ),
            NotificationReason::BuildFailed | NotificationReason::Unmergeable => (
                if is_dark {
                    Color32::from_rgb(252, 165, 165)
                } else {
                    Color32::from_rgb(185, 28, 28)
                },
                Color32::from_rgb(62, 27, 32),
                Color32::from_rgb(254, 226, 226),
            ),
            NotificationReason::Marked | NotificationReason::Other => (
                self.text_secondary,
                self.bg_elevated,
                Color32::from_rgb(236, 239, 245),
            ),
        };
        (fg, if is_dark { bg_dark } else { bg_light })
    }
}

/// Deterministic, visually pleasing pill colors for a project path so each project
/// is instantly recognizable at a glance.
pub fn project_badge_colors(project_path: &str, is_dark: bool) -> (Color32, Color32) {
    let mut hash: u32 = 2166136261;
    for b in project_path.as_bytes() {
        hash ^= *b as u32;
        hash = hash.wrapping_mul(16777619);
    }

    const DARK_PALETTE: &[(Color32, Color32)] = &[
        (
            Color32::from_rgb(147, 197, 253),
            Color32::from_rgb(25, 42, 66),
        ), // Sky
        (
            Color32::from_rgb(196, 181, 253),
            Color32::from_rgb(43, 33, 68),
        ), // Violet
        (
            Color32::from_rgb(110, 231, 183),
            Color32::from_rgb(20, 50, 44),
        ), // Emerald
        (
            Color32::from_rgb(253, 186, 116),
            Color32::from_rgb(58, 39, 24),
        ), // Orange
        (
            Color32::from_rgb(249, 168, 212),
            Color32::from_rgb(59, 30, 48),
        ), // Pink
        (
            Color32::from_rgb(103, 232, 249),
            Color32::from_rgb(20, 48, 56),
        ), // Cyan
        (
            Color32::from_rgb(253, 224, 71),
            Color32::from_rgb(54, 47, 21),
        ), // Yellow
        (
            Color32::from_rgb(165, 180, 252),
            Color32::from_rgb(33, 36, 68),
        ), // Indigo
    ];

    const LIGHT_PALETTE: &[(Color32, Color32)] = &[
        (
            Color32::from_rgb(29, 78, 216),
            Color32::from_rgb(219, 234, 254),
        ),
        (
            Color32::from_rgb(109, 40, 217),
            Color32::from_rgb(237, 233, 254),
        ),
        (
            Color32::from_rgb(4, 120, 87),
            Color32::from_rgb(209, 250, 229),
        ),
        (
            Color32::from_rgb(194, 65, 12),
            Color32::from_rgb(255, 237, 213),
        ),
        (
            Color32::from_rgb(190, 24, 93),
            Color32::from_rgb(252, 231, 243),
        ),
        (
            Color32::from_rgb(14, 116, 144),
            Color32::from_rgb(207, 250, 254),
        ),
        (
            Color32::from_rgb(161, 98, 7),
            Color32::from_rgb(254, 249, 195),
        ),
        (
            Color32::from_rgb(67, 56, 202),
            Color32::from_rgb(224, 231, 255),
        ),
    ];

    let list = if is_dark { DARK_PALETTE } else { LIGHT_PALETTE };
    list[(hash as usize) % list.len()]
}

pub fn apply_theme(ctx: &Context, theme: AppTheme) {
    let p = Palette::for_theme(theme);
    let mut visuals = match theme {
        AppTheme::Dark => Visuals::dark(),
        AppTheme::Light => Visuals::light(),
    };

    visuals.panel_fill = p.bg_canvas;
    visuals.window_fill = p.bg_surface;
    visuals.extreme_bg_color = p.bg_input;
    visuals.faint_bg_color = p.bg_elevated;
    visuals.code_bg_color = p.bg_code;
    visuals.hyperlink_color = p.accent_text;
    visuals.override_text_color = Some(p.text_primary);
    visuals.window_stroke = Stroke::new(1.0_f32, p.border_subtle);
    visuals.window_corner_radius = CornerRadius::same(12);

    visuals.widgets.noninteractive.bg_fill = p.bg_surface;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, p.text_secondary);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = p.bg_elevated;
    visuals.widgets.inactive.weak_bg_fill = p.bg_elevated;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, p.border_subtle);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = p.bg_hover;
    visuals.widgets.hovered.weak_bg_fill = p.bg_hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.border_strong);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = p.bg_selected;
    visuals.widgets.active.weak_bg_fill = p.bg_selected;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, p.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, p.text_primary);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    visuals.selection.bg_fill = p.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, p.accent);

    let mut style = Style {
        visuals,
        ..Default::default()
    };
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 6.0);
    style.spacing.window_margin = Margin::same(14);
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.bar_inner_margin = 2.0;
    style.spacing.scroll.floating = true;

    ctx.set_style(style);
}

pub fn render_pill(
    ui: &mut egui::Ui,
    text: &str,
    fg: Color32,
    bg: Color32,
    font_size: f32,
) -> egui::Response {
    egui::Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(5))
        .inner_margin(Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text)
                    .font(FontId::proportional(font_size))
                    .color(fg)
                    .strong(),
            )
        })
        .response
}

pub fn avatar_initials(name: &str) -> String {
    let mut parts = name.split_whitespace();
    let first = parts.next().and_then(|s| s.chars().next());
    let second = parts.next().and_then(|s| s.chars().next());
    match (first, second) {
        (Some(a), Some(b)) => format!("{}{}", a.to_uppercase(), b.to_uppercase()),
        (Some(a), None) => a.to_uppercase().to_string(),
        _ => "?".to_string(),
    }
}
