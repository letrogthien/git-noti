use crate::ui::theme::Palette;
use egui::{CornerRadius, FontId, Margin, RichText, Stroke, TextFormat, Ui};

/// Lightweight, ergonomic Markdown renderer tailored for GitLab comments & descriptions:
/// - Fenced code blocks (```...```)
/// - Blockquotes (> ...)
/// - Bullet lists (- / *)
/// - Inline `code`, **bold**, @mentions (highlighted!), and clickable URLs
pub fn render_markdown(ui: &mut Ui, text: &str, palette: &Palette) {
    let mut in_code_block = false;
    let mut code_buf = String::new();

    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            if in_code_block {
                render_code_block(ui, &code_buf, palette);
                code_buf.clear();
                in_code_block = false;
            } else {
                in_code_block = true;
            }
            continue;
        }

        if in_code_block {
            if !code_buf.is_empty() {
                code_buf.push('\n');
            }
            code_buf.push_str(line);
            continue;
        }

        if trimmed.is_empty() {
            ui.add_space(4.0);
            continue;
        }

        // Heading
        if let Some(rest) = trimmed
            .strip_prefix("### ")
            .or_else(|| trimmed.strip_prefix("## "))
            .or_else(|| trimmed.strip_prefix("# "))
        {
            ui.label(
                RichText::new(rest)
                    .size(13.5)
                    .strong()
                    .color(palette.text_primary),
            );
            continue;
        }

        // Blockquote
        if let Some(quote) = trimmed.strip_prefix("> ") {
            egui::Frame::new()
                .fill(palette.bg_code)
                .stroke(Stroke::new(1.0_f32, palette.border_subtle))
                .corner_radius(CornerRadius::same(4))
                .inner_margin(Margin::symmetric(8, 4))
                .show(ui, |ui| {
                    render_inline_rich(ui, quote, palette, true);
                });
            continue;
        }

        // Bullet item
        if let Some(item) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(RichText::new("•").color(palette.text_muted).size(12.5));
                render_inline_rich(ui, item, palette, false);
            });
            continue;
        }

        render_inline_rich(ui, line, palette, false);
    }

    if in_code_block && !code_buf.is_empty() {
        render_code_block(ui, &code_buf, palette);
    }
}

fn render_code_block(ui: &mut Ui, code: &str, palette: &Palette) {
    egui::Frame::new()
        .fill(palette.bg_code)
        .stroke(Stroke::new(1.0_f32, palette.border_subtle))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(10, 7))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(code)
                    .font(FontId::monospace(11.5))
                    .color(palette.text_primary),
            );
        });
    ui.add_space(2.0);
}

fn render_inline_rich(ui: &mut Ui, line: &str, palette: &Palette, muted: bool) {
    let base_color = if muted {
        palette.text_secondary
    } else {
        palette.text_primary
    };

    // If line contains a bare http(s) URL, split and render links interactively
    if line.contains("http://") || line.contains("https://") {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for token in line.split_whitespace() {
                if token.starts_with("http://") || token.starts_with("https://") {
                    let clean = token.trim_end_matches(&[')', '.', ',', ';'][..]);
                    let display = if clean.len() > 48 {
                        format!("{}…", &clean[..45])
                    } else {
                        clean.to_string()
                    };
                    if ui
                        .link(RichText::new(display).size(12.5).color(palette.accent_text))
                        .on_hover_text(clean)
                        .clicked()
                    {
                        let _ = open::that(clean);
                    }
                } else {
                    render_single_token(ui, token, palette, base_color);
                }
            }
        });
        return;
    }

    let mut job = egui::text::LayoutJob::default();
    let normal_fmt = TextFormat {
        font_id: FontId::proportional(12.5),
        color: base_color,
        ..Default::default()
    };
    let code_fmt = TextFormat {
        font_id: FontId::monospace(11.5),
        color: palette.accent_text,
        background: palette.bg_code,
        ..Default::default()
    };
    let bold_fmt = TextFormat {
        font_id: FontId::proportional(12.5),
        color: palette.text_primary,
        ..Default::default()
    };
    let mention_fmt = TextFormat {
        font_id: FontId::proportional(12.5),
        color: palette.mention_fg,
        background: palette.mention_bg,
        ..Default::default()
    };

    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    let mut buf = String::new();

    let flush_buf = |job: &mut egui::text::LayoutJob, buf: &mut String, fmt: &TextFormat| {
        if !buf.is_empty() {
            job.append(buf, 0.0, fmt.clone());
            buf.clear();
        }
    };

    while i < chars.len() {
        // Inline code: `...`
        if chars[i] == '`' {
            if let Some(end) = chars[i + 1..].iter().position(|&c| c == '`') {
                flush_buf(&mut job, &mut buf, &normal_fmt);
                let code_str: String = chars[i + 1..i + 1 + end].iter().collect();
                job.append(&format!(" {} ", code_str), 0.0, code_fmt.clone());
                i += end + 2;
                continue;
            }
        }

        // Bold: **...**
        if i + 1 < chars.len() && chars[i] == '*' && chars[i + 1] == '*' {
            if let Some(end) = (i + 2..chars.len().saturating_sub(1))
                .find(|&k| chars[k] == '*' && chars[k + 1] == '*')
            {
                flush_buf(&mut job, &mut buf, &normal_fmt);
                let bold_str: String = chars[i + 2..end].iter().collect();
                job.append(&bold_str, 0.0, bold_fmt.clone());
                i = end + 2;
                continue;
            }
        }

        // @mention highlight
        if chars[i] == '@' && (i == 0 || !chars[i - 1].is_alphanumeric()) {
            let mut end = i + 1;
            while end < chars.len()
                && (chars[end].is_alphanumeric()
                    || chars[end] == '_'
                    || chars[end] == '-'
                    || chars[end] == '.')
            {
                end += 1;
            }
            if end > i + 1 {
                flush_buf(&mut job, &mut buf, &normal_fmt);
                let mention_str: String = chars[i..end].iter().collect();
                job.append(&mention_str, 0.0, mention_fmt.clone());
                i = end;
                continue;
            }
        }

        buf.push(chars[i]);
        i += 1;
    }

    flush_buf(&mut job, &mut buf, &normal_fmt);
    ui.label(job);
}

fn render_single_token(ui: &mut Ui, token: &str, palette: &Palette, base_color: egui::Color32) {
    if token.starts_with('@') && token.len() > 1 {
        ui.label(
            RichText::new(token)
                .size(12.5)
                .color(palette.mention_fg)
                .background_color(palette.mention_bg),
        );
    } else if token.starts_with('`') && token.ends_with('`') && token.len() > 2 {
        ui.label(
            RichText::new(&token[1..token.len() - 1])
                .font(FontId::monospace(11.5))
                .color(palette.accent_text)
                .background_color(palette.bg_code),
        );
    } else {
        ui.label(RichText::new(token).size(12.5).color(base_color));
    }
}
