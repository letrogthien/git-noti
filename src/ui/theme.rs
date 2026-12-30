use crate::models::AppTheme;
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
}

impl Palette {
    pub fn for_theme(theme: AppTheme) -> Self {
        match theme {
            AppTheme::Dark => Self::dark(),
            AppTheme::Light => Self::light(),
        }
    }

    pub fn dark() -> Self {
        Self {
            bg_canvas: Color32::from_rgb(17, 18, 25),
            bg_surface: Color32::from_rgb(24, 26, 36),
            bg_elevated: Color32::from_rgb(31, 34, 47),
            bg_hover: Color32::from_rgb(36, 40, 56),
            bg_selected: Color32::from_rgb(40, 44, 62),
            bg_input: Color32::from_rgb(20, 22, 31),
            bg_code: Color32::from_rgb(15, 16, 23),
            border_subtle: Color32::from_rgb(42, 46, 63),
            border_strong: Color32::from_rgb(63, 69, 94),
            text_primary: Color32::from_rgb(233, 236, 246),
            text_secondary: Color32::from_rgb(166, 174, 198),
            text_muted: Color32::from_rgb(112, 120, 145),
            accent: Color32::from_rgb(252, 109, 38),
            accent_soft: Color32::from_rgba_premultiplied(252, 109, 38, 34),
            accent_text: Color32::from_rgb(255, 146, 92),
            success: Color32::from_rgb(74, 222, 128),
            warning: Color32::from_rgb(251, 191, 36),
            danger: Color32::from_rgb(248, 113, 113),
            info: Color32::from_rgb(129, 140, 248),
            mention_bg: Color32::from_rgba_premultiplied(129, 140, 248, 38),
        }
    }

    pub fn light() -> Self {
        Self {
            bg_canvas: Color32::from_rgb(245, 246, 250),
            bg_surface: Color32::from_rgb(255, 255, 255),
            bg_elevated: Color32::from_rgb(248, 249, 252),
            bg_hover: Color32::from_rgb(239, 242, 249),
            bg_selected: Color32::from_rgb(233, 238, 250),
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
        }
    }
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
