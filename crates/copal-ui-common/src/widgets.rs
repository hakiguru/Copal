//! Copal widgets: buttons, tabs, section titles. They follow the current theme.

use egui::{Align2, FontId, Rect, Response, Sense, Ui, Vec2, WidgetText, pos2, vec2};

use crate::crystal::paint_sparkle;
use crate::look::{Edge, Look, State};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    /// Everyday button.
    Normal,
    /// The main action of a step (Slice, Export, Auto supports).
    Primary,
}

fn state_of(response: &Response) -> State {
    if response.is_pointer_button_down_on() {
        State::Pressed
    } else if response.hovered() {
        State::Hovered
    } else {
        State::Idle
    }
}

/// A button with the theme's outline. Brighter on hover, darker when pressed.
pub fn button(ui: &mut Ui, look: &Look, kind: ButtonKind, text: impl Into<WidgetText>) -> Response {
    button_sized(ui, look, kind, text, None)
}

/// Like [`button`], with an optional minimum width.
pub fn button_sized(
    ui: &mut Ui,
    look: &Look,
    kind: ButtonKind,
    text: impl Into<WidgetText>,
    width: Option<f32>,
) -> Response {
    let pad = ui.spacing().button_padding + Vec2::splat(if look.art() { 2.0 } else { 1.0 });
    let galley = text.into().into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Button,
    );
    let mut size = galley.size() + 2.0 * pad;
    size.y = size.y.max(ui.spacing().interact_size.y + 2.0);
    if let Some(w) = width {
        size.x = size.x.max(w);
    }
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let p = &look.pal;
        let state = state_of(&response);
        let fill = match (kind, state) {
            (_, State::Pressed) => p.pressed,
            (ButtonKind::Primary, State::Hovered) => p.primary_fill_hover,
            (ButtonKind::Primary, _) => p.primary_fill,
            (ButtonKind::Normal, State::Hovered) => p.raised_hover,
            (ButtonKind::Normal, _) => p.raised,
        };
        let text_color = if !ui.is_enabled() {
            p.text_faint
        } else if kind == ButtonKind::Primary {
            p.accent_text
        } else {
            p.text
        };
        let painter = ui.painter();
        painter.rect_filled(rect, look.radius(Edge::Button), fill);
        look.outline(painter, rect, Edge::Button, state);
        painter.galley(rect.center() - galley.size() / 2.0, galley, text_color);
        if look.decorations() && kind == ButtonKind::Primary && state == State::Hovered {
            paint_sparkle(painter, rect.left_top() + vec2(2.0, 2.0), 1.5, 1);
        }
    }
    response
}

/// The width a text takes in the font of labels.
pub fn text_width(ui: &Ui, text: &str) -> f32 {
    let font = ui.style().text_styles[&egui::TextStyle::Body].clone();
    ui.painter()
        .layout_no_wrap(text.to_string(), font, egui::Color32::PLACEHOLDER)
        .size()
        .x
}

/// The width [`button`] needs for its text, so a field next to it can take what is left.
pub fn button_width(ui: &Ui, look: &Look, text: &str) -> f32 {
    let font = ui.style().text_styles[&egui::TextStyle::Button].clone();
    let pad = ui.spacing().button_padding + Vec2::splat(if look.art() { 2.0 } else { 1.0 });
    ui.painter()
        .layout_no_wrap(text.to_string(), font, egui::Color32::PLACEHOLDER)
        .size()
        .x
        + 2.0 * pad.x
}

/// A row of buttons of the same width that fills the panel, so tools line up in neat columns.
/// Each item is (label, hint, enabled); the texts can be `&str` or `String`. Returns the number
/// of the clicked button. When the panel is too narrow for one row, the buttons wrap.
pub fn button_row<S: AsRef<str>>(
    ui: &mut Ui,
    look: &Look,
    items: &[(S, S, bool)],
) -> Option<usize> {
    let n = items.len().max(1) as f32;
    let gap = ui.spacing().item_spacing.x;
    let width = ((ui.available_width() - gap * (n - 1.0)) / n)
        .floor()
        .max(24.0);
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        for (i, (label, hint, enabled)) in items.iter().enumerate() {
            ui.add_enabled_ui(*enabled, |ui| {
                let mut r = button_sized(ui, look, ButtonKind::Normal, label.as_ref(), Some(width));
                if !hint.as_ref().is_empty() {
                    r = r.on_hover_text(hint.as_ref());
                }
                if r.clicked() {
                    clicked = Some(i);
                }
            });
        }
    });
    clicked
}

/// A row of choices of the same width that fills the panel; the chosen one is outlined.
/// Each item is (label, hint); the texts can be `&str` or `String`. Returns the number of the
/// clicked choice.
pub fn choice_row<S: AsRef<str>>(
    ui: &mut Ui,
    look: &Look,
    items: &[(S, S)],
    selected: Option<usize>,
) -> Option<usize> {
    let n = items.len().max(1) as f32;
    let gap = ui.spacing().item_spacing.x;
    let width = ((ui.available_width() - gap * (n - 1.0)) / n)
        .floor()
        .max(24.0);
    let height = ui.spacing().interact_size.y + 2.0;
    let mut clicked = None;
    ui.horizontal_wrapped(|ui| {
        for (i, (label, hint)) in items.iter().enumerate() {
            let (rect, mut r) = ui.allocate_exact_size(vec2(width, height), Sense::click());
            if ui.is_rect_visible(rect) {
                let p = &look.pal;
                let on = selected == Some(i);
                let painter = ui.painter();
                if on {
                    painter.rect_filled(rect, look.radius(Edge::Button), p.raised);
                    look.outline(painter, rect, Edge::Button, State::Selected);
                } else if r.hovered() {
                    painter.rect_filled(rect, look.radius(Edge::Button), p.raised_hover);
                }
                let color = match (on, r.hovered()) {
                    (true, _) => p.accent_text,
                    (false, true) => p.text,
                    (false, false) => p.text_weak,
                };
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    label.as_ref(),
                    FontId::proportional(12.5),
                    color,
                );
            }
            if !hint.as_ref().is_empty() {
                r = r.on_hover_text(hint.as_ref());
            }
            if r.clicked() {
                clicked = Some(i);
            }
        }
    });
    clicked
}

/// A big workflow tab (Prepare / Supports / Slice & Export).
pub fn tab(ui: &mut Ui, look: &Look, selected: bool, number: usize, text: &str) -> Response {
    let size = vec2(ui.available_width(), 40.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let p = &look.pal;
        let painter = ui.painter();
        let hovered = response.hovered();
        if selected {
            painter.rect_filled(rect, look.radius(Edge::Button), p.raised);
            look.outline(painter, rect, Edge::Button, State::Selected);
            if look.decorations() {
                paint_sparkle(painter, rect.right_top() + vec2(-6.0, 6.0), 1.5, 1);
            }
        } else if hovered {
            painter.rect_filled(rect, look.radius(Edge::Button), p.raised_hover);
        }
        let color = match (selected, hovered) {
            (true, _) => p.accent_text,
            (false, true) => p.text,
            (false, false) => p.text_weak,
        };
        let num_color = if selected { p.accent } else { p.text_faint };
        painter.text(
            pos2(rect.left() + 14.0, rect.center().y),
            Align2::LEFT_CENTER,
            format!("{number}"),
            FontId::monospace(13.0),
            num_color,
        );
        painter.text(
            pos2(rect.left() + 32.0, rect.center().y),
            Align2::LEFT_CENTER,
            text.to_uppercase(),
            FontId::proportional(13.5),
            color,
        );
    }
    response
}

/// A small section title: an accent tick and quiet uppercase text.
pub fn section(ui: &mut Ui, look: &Look, title: &str) {
    ui.add_space(6.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 18.0), Sense::hover());
    let tick = Rect::from_min_size(pos2(rect.left(), rect.center().y - 3.0), vec2(6.0, 6.0));
    let radius = if look.art() { 0.0 } else { 3.0 };
    ui.painter().rect_filled(tick, radius, look.pal.accent);
    ui.painter().text(
        pos2(rect.left() + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        title.to_uppercase(),
        FontId::proportional(11.5),
        look.pal.text_weak,
    );
}

/// How long the mark at the right of a step title takes to draw itself, seconds.
pub const MARK_DRAW: f32 = 0.45;
/// How long it stays after that, and how long it takes to fade away, seconds.
pub const MARK_HOLD: f32 = 4.0;
pub const MARK_FADE: f32 = 0.6;

/// A small loading sign: a ring of dots that turns.
pub fn spinner(
    painter: &egui::Painter,
    center: egui::Pos2,
    radius: f32,
    time: f32,
    color: egui::Color32,
) {
    const DOTS: usize = 9;
    for k in 0..DOTS {
        let a = time * 7.0 + k as f32 / DOTS as f32 * std::f32::consts::TAU;
        let bright = (k as f32 + 1.0) / DOTS as f32;
        painter.circle_filled(
            center + vec2(a.cos(), a.sin()) * radius,
            radius * 0.2 + 0.25,
            color.gamma_multiply(0.15 + 0.85 * bright * bright),
        );
    }
}

/// The mark that says how a step went: a tick drawn from its short end round the corner to the
/// end of its long stroke, or a cross whose two strokes start at the top at the same time and
/// cross. `age` is the time since it appeared, in seconds. Returns false once it has faded.
pub fn status_mark(
    painter: &egui::Painter,
    center: egui::Pos2,
    size: f32,
    ok: bool,
    age: f32,
    look: &Look,
) -> bool {
    if !(0.0..MARK_HOLD + MARK_FADE).contains(&age) {
        return false;
    }
    // Lite shows the finished mark at once and takes it away without a fade.
    let still = !look.animated();
    if still && age >= MARK_HOLD {
        return false;
    }
    let fade = if age > MARK_HOLD {
        1.0 - (age - MARK_HOLD) / MARK_FADE
    } else {
        1.0
    };
    let t = (age / MARK_DRAW).clamp(0.0, 1.0);
    let t = if still { 1.0 } else { 1.0 - (1.0 - t).powi(3) };
    let h = size / 2.0;
    let color = if ok { look.pal.ok } else { look.pal.error };
    let stroke = egui::Stroke::new(1.9, color.gamma_multiply(fade));
    if ok {
        let (p0, p1, p2) = (
            center + vec2(-h, 0.1 * h),
            center + vec2(-0.25 * h, 0.8 * h),
            center + vec2(h, -0.8 * h),
        );
        let (short, long) = ((p1 - p0).length(), (p2 - p1).length());
        let drawn = t * (short + long);
        if drawn <= short {
            painter.line_segment([p0, p0 + (p1 - p0) * (drawn / short)], stroke);
        } else {
            painter.line_segment([p0, p1], stroke);
            painter.line_segment([p1, p1 + (p2 - p1) * ((drawn - short) / long)], stroke);
        }
    } else {
        let r = 0.8 * h;
        let (a, b) = (center + vec2(-r, -r), center + vec2(r, r));
        let (c, d) = (center + vec2(r, -r), center + vec2(-r, r));
        painter.line_segment([a, a + (b - a) * t], stroke);
        painter.line_segment([c, c + (d - c) * t], stroke);
    }
    true
}

/// A section title with a checkbox in front of it: "Prepare for printing" runs the checked
/// steps. While a step works a small loading sign turns at the right of its name; when it is
/// done a tick or a cross is drawn there (`mark`: how it went and how long ago, in seconds).
/// Returns true when the checkbox was clicked.
pub fn section_step(
    ui: &mut Ui,
    look: &Look,
    title: &str,
    checked: &mut bool,
    hint: &str,
    busy: bool,
    mark: Option<(bool, f32)>,
) -> bool {
    ui.add_space(6.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 20.0), Sense::hover());
    let p = &look.pal;
    let painter = ui.painter();
    let cy = rect.center().y;
    let font = FontId::proportional(11.5);
    let text = title.to_uppercase();
    let galley = painter.layout_no_wrap(text, font, egui::Color32::PLACEHOLDER);

    let mut clicked = false;
    if ui.is_rect_visible(rect) {
        let box_rect = Rect::from_center_size(pos2(rect.left() + 8.0, cy), vec2(14.0, 14.0));
        let r = ui.interact(
            box_rect,
            ui.make_persistent_id(("step", title)),
            Sense::click(),
        );
        clicked = r.clicked();
        if clicked {
            *checked = !*checked;
        }
        let radius = if look.art() { 0.0 } else { 3.0 };
        let color = if *checked {
            p.accent
        } else if r.hovered() {
            p.accent_hover
        } else {
            p.text_faint
        };
        painter.rect_stroke(
            box_rect,
            radius,
            egui::Stroke::new(1.3, color),
            egui::StrokeKind::Inside,
        );
        if *checked {
            painter.rect_filled(box_rect, radius, p.accent);
            let s = box_rect.size().x;
            let o = box_rect.left_top();
            let w = egui::Stroke::new(1.9, p.void);
            let (a, b, c) = (
                o + vec2(0.24 * s, 0.52 * s),
                o + vec2(0.43 * s, 0.71 * s),
                o + vec2(0.77 * s, 0.3 * s),
            );
            painter.line_segment([a, b], w);
            painter.line_segment([b, c], w);
        }
        let title_at = pos2(rect.left() + 24.0, cy);
        painter.galley(
            title_at - vec2(0.0, galley.size().y / 2.0),
            galley.clone(),
            p.text_weak,
        );
        let mark_at = pos2(title_at.x + galley.size().x + 11.0, cy);
        if busy {
            spinner(painter, mark_at, 5.5, ui.input(|i| i.time) as f32, p.accent);
            ui.ctx().request_repaint();
        } else if let Some((ok, age)) = mark
            && status_mark(painter, mark_at, 13.0, ok, age, look)
            && look.animated()
        {
            ui.ctx().request_repaint();
        }
    }
    if !hint.is_empty() {
        let _ = painter;
        ui.interact(
            rect,
            ui.make_persistent_id(("step-hint", title)),
            Sense::hover(),
        )
        .on_hover_text(hint);
    }
    clicked
}

/// The wordmark image at a whole-number scale, so pixels stay sharp.
pub fn wordmark(ui: &mut Ui, look: &Look, height: f32) -> Response {
    let [w, h] = look.wordmark.size();
    let scale = (height / h as f32).round().max(1.0);
    let size = vec2(w as f32 * scale, h as f32 * scale);
    ui.add(egui::Image::new((look.wordmark.id(), size)))
}

/// A currency as the UI font can draw it: signs the font lacks (₽, ₴, ₸ …) become their codes.
pub fn currency_text(ctx: &egui::Context, currency: &str) -> String {
    let font = egui::FontId::proportional(14.0);
    if ctx.fonts_mut(|f| f.has_glyphs(&font, currency)) {
        return currency.to_string();
    }
    currency
        .chars()
        .map(|c| match c {
            '₽' => "RUB".to_string(),
            '₴' => "UAH".to_string(),
            '₸' => "KZT".to_string(),
            '₹' => "INR".to_string(),
            '₺' => "TRY".to_string(),
            '₩' => "KRW".to_string(),
            '₪' => "ILS".to_string(),
            '₫' => "VND".to_string(),
            '₱' => "PHP".to_string(),
            '₦' => "NGN".to_string(),
            '₾' => "GEL".to_string(),
            c => c.to_string(),
        })
        .collect()
}
