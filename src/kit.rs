//! The building blocks of panels: cards, switches, segmented choices,
//! list rows, buttons, the search field, chips and pills. Colors from
//! [`Palette::of`].

use egui::{Color32, CornerRadius, Margin, Response, RichText, Sense, Stroke, TextEdit, UiBuilder};
use egui_phosphor::regular as icon;

use crate::HAIRLINE;
use crate::palette::Palette;

/// Space between two cards.
const CARD_GAP: f32 = 10.0;

/// The fill and border of a card.
fn card_colors(ui: &egui::Ui) -> (Color32, Color32) {
    let p = Palette::of(ui);
    (p.bg, p.border)
}

/// The accent as text: lighter on the dark theme, to be read.
pub fn accent_text(ui: &egui::Ui) -> Color32 {
    Palette::of(ui).accent_text
}

/// The cyan as text: darker on the light theme.
pub fn cyan_text(ui: &egui::Ui) -> Color32 {
    Palette::of(ui).cyan
}

/// Green, for what went well.
pub fn ok_text(ui: &egui::Ui) -> Color32 {
    Palette::of(ui).success
}

/// `color` made light or dark enough to be read on the panel (4.5:1).
pub fn readable(ui: &egui::Ui, color: Color32) -> Color32 {
    crate::color::readable_on(color, Palette::of(ui).panel, 4.5)
}

/// A row under the pointer.
pub fn hover_color(ui: &egui::Ui) -> Color32 {
    let p = Palette::of(ui);
    if p.dark { p.night_hover } else { p.hover }
}

/// A rounded card around `body`, its buttons and menus standing out from
/// it.
pub fn card_frame<R>(ui: &mut egui::Ui, body: impl FnOnce(&mut egui::Ui) -> R) -> R {
    let p = Palette::of(ui);
    let (fill, border) = card_colors(ui);
    let inner = egui::Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(HAIRLINE, border))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            let widgets = &mut ui.visuals_mut().widgets;
            let (fill, hovered, stroke) = (p.control, p.control_hover, p.field_border);
            widgets.inactive.weak_bg_fill = fill;
            widgets.inactive.bg_stroke = Stroke::new(HAIRLINE, stroke);
            widgets.hovered.weak_bg_fill = hovered;
            // As tall as the text fields.
            ui.spacing_mut().interact_size.y = 28.0;
            ui.spacing_mut().button_padding = egui::vec2(10.0, 5.0);
            body(ui)
        })
        .inner;
    ui.add_space(CARD_GAP);
    inner
}

/// A section: a card with its icon in a violet badge, its title and hint,
/// then its controls.
pub fn card(
    ui: &mut egui::Ui,
    glyph: &str,
    title: &str,
    hint: Option<&str>,
    body: impl FnOnce(&mut egui::Ui),
) {
    card_frame(ui, |ui| {
        card_title(ui, glyph, title, hint);
        ui.add_space(6.0);
        ui.spacing_mut().item_spacing.y = 8.0;
        body(ui);
    });
}

/// A card's head: the badge, the title and the hint under it.
pub fn card_title(ui: &mut egui::Ui, glyph: &str, title: &str, hint: Option<&str>) {
    let accent = Palette::of(ui).gradient[1];
    ui.horizontal(|ui| {
        badge(ui, glyph, 28.0, accent);
        ui.add_space(4.0);
        let title = RichText::new(title).strong().size(15.0);
        match hint {
            None => {
                ui.label(title);
            }
            Some(hint) => {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.label(title);
                    ui.add(egui::Label::new(RichText::new(hint).weak().size(12.5)).wrap());
                });
            }
        }
    });
}

/// A glyph in the chrome's text, on a rounded square of `fill` (a violet
/// of the gradient).
pub fn badge(ui: &mut egui::Ui, glyph: &str, side: f32, fill: Color32) -> Response {
    let ink = Palette::of(ui).chrome_text;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(side, side), Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same((side * 0.28) as u8), fill);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        glyph,
        egui::FontId::proportional(side * 0.57),
        ink,
    );
    response
}

/// A row of a list: `body` laid out across the width, the row lit under
/// the pointer. Its response is for clicks outside the buttons in `body`.
pub fn list_row(ui: &mut egui::Ui, body: impl FnOnce(&mut egui::Ui)) -> Response {
    let background = ui.painter().add(egui::Shape::Noop);
    let response = ui
        .scope_builder(UiBuilder::new().sense(Sense::click()), |ui| {
            egui::Frame::NONE
                .inner_margin(Margin::symmetric(8, 6))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    // Rows as tall as their badge and two lines of text,
                    // everything centered in them.
                    ui.spacing_mut().interact_size.y = 32.0;
                    body(ui);
                });
        })
        .response;
    if ui.rect_contains_pointer(response.rect) {
        ui.painter().set(
            background,
            egui::Shape::rect_filled(response.rect, CornerRadius::same(8), hover_color(ui)),
        );
    }
    response
}

/// A small heading over a part of a list.
pub fn list_heading(ui: &mut egui::Ui, text: &str) {
    ui.add_space(6.0);
    ui.label(
        RichText::new(text.to_uppercase())
            .size(11.0)
            .strong()
            .color(ui.visuals().weak_text_color()),
    );
    ui.add_space(2.0);
}

/// A button filled with the accent: the main thing to do.
pub fn primary_button(ui: &mut egui::Ui, text: impl Into<String>, enabled: bool) -> Response {
    let p = Palette::of(ui);
    let text = RichText::new(text.into()).color(p.chrome_text).strong();
    ui.add_enabled(
        enabled,
        egui::Button::new(text)
            .fill(p.gradient[1])
            .stroke(Stroke::NONE)
            .corner_radius(CornerRadius::same(8)),
    )
}

/// A button in red: removes or clears something for good.
pub fn danger_button(ui: &mut egui::Ui, text: impl Into<String>, enabled: bool) -> Response {
    let red = Palette::of(ui).error;
    let text = RichText::new(text.into()).color(red);
    ui.add_enabled(
        enabled,
        egui::Button::new(text)
            .fill(red.gamma_multiply(0.12))
            .stroke(Stroke::new(HAIRLINE, red.gamma_multiply(0.5)))
            .corner_radius(CornerRadius::same(8)),
    )
}

/// An icon button without a frame, lit under the pointer. `glyph` is a
/// plain glyph, or [`RichText`] for its size and colour.
pub fn icon_button(ui: &mut egui::Ui, glyph: impl Into<egui::WidgetText>, tip: &str) -> Response {
    hover_fill(ui, |ui| ui.add(egui::Button::new(glyph).frame(false))).on_hover_text(tip)
}

/// A text field as tall as the buttons, rounded.
pub fn field<'t>(text: &'t mut dyn egui::TextBuffer, hint: &str) -> TextEdit<'t> {
    TextEdit::singleline(text)
        .hint_text(hint)
        .desired_width(f32::INFINITY)
        .margin(Margin::symmetric(8, 6))
}

/// The field that filters a list: a magnifier, the text, a cross to empty
/// it.
pub fn search_field(ui: &mut egui::Ui, text: &mut String, hint: &str) -> Response {
    let p = Palette::of(ui);
    let (fill, border) = (p.field, p.field_border);
    egui::Frame::NONE
        .fill(fill)
        .stroke(Stroke::new(HAIRLINE, border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(icon::MAGNIFYING_GLASS).weak());
                let clear = if text.is_empty() { 0.0 } else { 22.0 };
                let response = ui.add(
                    TextEdit::singleline(text)
                        .hint_text(hint)
                        .frame(false)
                        .desired_width(ui.available_width() - clear),
                );
                if !text.is_empty()
                    && hover_fill(ui, |ui| {
                        ui.add(egui::Button::new(icon::X).frame(false).small())
                    })
                    .clicked()
                {
                    text.clear();
                }
                response
            })
            .inner
        })
        .inner
}

/// A big faint icon and a sentence: a list with nothing in it.
pub fn empty_state(ui: &mut egui::Ui, glyph: &str, text: &str) {
    ui.add_space(24.0);
    ui.vertical_centered(|ui| {
        ui.label(
            RichText::new(glyph)
                .size(40.0)
                .color(ui.visuals().weak_text_color().gamma_multiply(0.7)),
        );
        ui.add_space(6.0);
        ui.add(egui::Label::new(RichText::new(text).weak()).wrap());
    });
    ui.add_space(24.0);
}

/// A small rounded label: a state, a count.
pub fn chip(ui: &mut egui::Ui, text: &str, color: Color32) -> Response {
    let color = readable(ui, color);
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_owned(), egui::FontId::proportional(11.5), color);
    let size = galley.size() + egui::vec2(14.0, 6.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(255), color.gamma_multiply(0.16));
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
    response
}

/// A small rounded label filled with `fill` (a palette color: the accent,
/// `success`…), its text whichever of the palette's reads best on it,
/// made readable (4.5:1) if none does: a count, a status.
pub fn pill(ui: &mut egui::Ui, text: &str, fill: Color32) -> Response {
    use crate::color::{contrast, readable_on};
    let p = Palette::of(ui);
    let best = [p.text, p.bg, p.chrome_text]
        .into_iter()
        .max_by(|a, b| contrast(*a, fill).total_cmp(&contrast(*b, fill)))
        .unwrap_or(p.text);
    let ink = readable_on(best, fill, 4.5);
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_owned(), egui::FontId::proportional(11.5), ink);
    let size = galley.size() + egui::vec2(14.0, 6.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter()
        .rect_filled(rect, CornerRadius::same(255), fill);
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, ink);
    response
}

/// An on/off switch, drawn alone. Returns whether it was clicked.
pub fn switch(ui: &mut egui::Ui, on: bool) -> Response {
    const SWITCH: egui::Vec2 = egui::vec2(36.0, 20.0);
    let (rect, response) = ui.allocate_exact_size(SWITCH, Sense::click());
    let how_on = ui.ctx().animate_bool(response.id, on);
    let p = Palette::of(ui);
    let fill = egui::lerp(
        egui::Rgba::from(p.field_border)..=egui::Rgba::from(p.gradient[1]),
        how_on,
    );
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(255),
        Color32::from(fill),
        ui.visuals().widgets.inactive.bg_stroke,
        egui::StrokeKind::Inside,
    );
    let knob = egui::pos2(
        egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, how_on),
        rect.center().y,
    );
    painter.circle_filled(knob, 7.0, p.chrome_text);
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// A setting on or off: its text, a switch at the right (the whole row
/// toggles it). Returns whether it changed.
pub fn switch_row(ui: &mut egui::Ui, text: &str, tip: Option<&str>, on: &mut bool) -> bool {
    let row = ui.horizontal(|ui| {
        let label_width = ui.available_width() - 36.0 - ui.spacing().item_spacing.x;
        let label = ui
            .allocate_ui(egui::vec2(label_width, 0.0), |ui| {
                ui.set_width(label_width);
                ui.add(egui::Label::new(text).wrap().sense(Sense::click()))
            })
            .inner;
        label | switch(ui, *on)
    });
    let response = row.inner;
    let response = match tip {
        Some(tip) => response.on_hover_text(tip),
        None => response,
    };
    if response.hovered() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    if response.clicked() {
        *on = !*on;
        return true;
    }
    false
}

/// Options side by side in one rounded bar, the chosen one in violet.
/// Returns the one clicked, if another; no option draws nothing.
pub fn segmented(ui: &mut egui::Ui, options: &[(&str, &str)], chosen: usize) -> Option<usize> {
    if options.is_empty() {
        return None;
    }
    let mut picked = None;
    egui::Frame::NONE
        .fill(ui.visuals().extreme_bg_color)
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            let width =
                (ui.available_width() - 3.0 * (options.len() - 1) as f32) / options.len() as f32;
            ui.horizontal(|ui| {
                for (i, (glyph, text)) in options.iter().enumerate() {
                    let label = if text.is_empty() {
                        (*glyph).to_owned()
                    } else {
                        format!("{glyph} {text}")
                    };
                    if segment(ui, width, &label, i == chosen).clicked() && i != chosen {
                        picked = Some(i);
                    }
                }
            });
        });
    picked
}

/// One option of a segmented bar.
fn segment(ui: &mut egui::Ui, width: f32, label: &str, selected: bool) -> Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 28.0), Sense::click());
    let p = Palette::of(ui);
    let fill = if selected {
        p.gradient[1]
    } else if response.hovered() {
        ui.visuals().widgets.hovered.weak_bg_fill
    } else {
        Color32::TRANSPARENT
    };
    ui.painter().rect_filled(rect, CornerRadius::same(8), fill);
    let color = if selected {
        p.chrome_text
    } else {
        ui.visuals().text_color()
    };
    let galley = ui.painter().layout(
        label.to_owned(),
        egui::FontId::proportional(13.5),
        color,
        width - 8.0,
    );
    ui.painter()
        .galley(rect.center() - galley.size() / 2.0, galley, color);
    if response.hovered() && !selected {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// The panel's views as icons in one bar, each named in its tooltip.
/// Returns the one clicked, if another; no view draws nothing.
pub fn icon_tabs(ui: &mut egui::Ui, tabs: &[(&str, &str, bool)], chosen: usize) -> Option<usize> {
    if tabs.is_empty() {
        return None;
    }
    let cyan = Palette::of(ui).cyan;
    let mut picked = None;
    egui::Frame::NONE
        .fill(ui.visuals().extreme_bg_color)
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::same(3))
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            let width = (ui.available_width() - 2.0 * (tabs.len() - 1) as f32) / tabs.len() as f32;
            ui.horizontal(|ui| {
                for (i, (glyph, name, dot)) in tabs.iter().enumerate() {
                    let response = segment(ui, width, glyph, i == chosen).on_hover_text(*name);
                    if *dot {
                        let at = response.rect.right_top() + egui::vec2(-7.0, 7.0);
                        ui.painter().circle_filled(at, 3.5, cyan);
                    }
                    if response.clicked() && i != chosen {
                        picked = Some(i);
                    }
                }
            });
        });
    picked
}

/// `add`'s button with a light fill under the pointer (darker while
/// pressed), and the pointing hand.
pub fn hover_fill(
    ui: &mut egui::Ui,
    add: impl FnOnce(&mut egui::Ui) -> egui::Response,
) -> egui::Response {
    // Reserved before the button, so that the background is under it.
    let background = ui.painter().add(egui::Shape::Noop);
    let response = add(ui);
    if response.hovered() && response.enabled() {
        let pressed = response.is_pointer_button_down_on();
        let fill = hover_tint(&Palette::of(ui), pressed);
        ui.painter().set(
            background,
            egui::epaint::RectShape::filled(response.rect.expand(2.0), CornerRadius::same(6), fill),
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    response
}

/// A see-through tint of the text, over whatever is under a button: lit
/// under the pointer, more while pressed.
fn hover_tint(p: &Palette, pressed: bool) -> Color32 {
    let strength: u8 = match (p.dark, pressed) {
        (true, false) => 30,
        (true, true) => 56,
        (false, false) => 18,
        (false, true) => 36,
    };
    p.text.gamma_multiply(f32::from(strength) / 255.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::frame;

    /// The texts painted in one frame of `body`, with their color, the
    /// palettes `ps` stored, with their visuals or egui's.
    fn painted_texts(
        ps: &crate::Palettes,
        with_visuals: bool,
        mut body: impl FnMut(&mut egui::Ui),
    ) -> Vec<(String, Color32)> {
        let ctx = egui::Context::default();
        if with_visuals {
            crate::install_visuals(&ctx, ps, egui::ThemePreference::Dark);
        } else {
            ctx.set_theme(egui::ThemePreference::Dark);
            ps.store(&ctx);
        }
        let input = egui::RawInput {
            screen_rect: Some(crate::test_util::SCREEN),
            ..Default::default()
        };
        ctx.run(input, |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| body(ui));
        })
        .shapes
        .into_iter()
        .filter_map(|s| match s.shape {
            egui::Shape::Text(t) => {
                let section = t.galley.job.sections.first().map(|s| s.format.color);
                let color = t
                    .override_text_color
                    .or(section.filter(|c| *c != Color32::PLACEHOLDER))
                    .unwrap_or(t.fallback_color);
                Some((t.galley.text().to_owned(), color))
            }
            _ => None,
        })
        .collect()
    }

    fn seeded() -> Palette {
        use crate::color::rgb;
        Palette::from_seed(rgb(0x272822), rgb(0xf8f8f2), rgb(0xa6e22e))
    }

    fn color_of(texts: &[(String, Color32)], text: &str) -> Color32 {
        texts
            .iter()
            .find(|(t, _)| t == text)
            .unwrap_or_else(|| panic!("{text} not in {texts:?}"))
            .1
    }

    #[test]
    fn the_danger_button_takes_the_palettes_error() {
        let p = seeded();
        let texts = painted_texts(&crate::Palettes::same(p), false, |ui| {
            danger_button(ui, "Delete", true);
        });
        assert_eq!(color_of(&texts, "Delete"), p.error);
    }

    #[test]
    fn weak_texts_fade_the_palettes_text_toward_its_panel() {
        let p = seeded();
        let texts = painted_texts(&crate::Palettes::same(p), true, |ui| {
            list_heading(ui, "heading");
            empty_state(ui, icon::TRAY, "Nothing here");
            card_title(ui, icon::GEAR, "Title", Some("hint"));
        });
        let weak = egui::ecolor::tint_color_towards(p.text, p.panel);
        assert_eq!(color_of(&texts, "HEADING"), weak);
        assert_eq!(color_of(&texts, "Nothing here"), weak);
        assert_eq!(color_of(&texts, "hint"), weak);
    }

    #[test]
    fn a_light_card_is_filled_with_the_palettes_background() {
        use crate::color::rgb;
        let p = Palette::from_seed(rgb(0xfdf6e3), rgb(0x586e75), rgb(0x268bd2));
        assert!(!p.dark);
        let ctx = egui::Context::default();
        crate::install_visuals(
            &ctx,
            &crate::Palettes::same(p),
            egui::ThemePreference::Light,
        );
        let shapes = crate::test_util::shapes(&ctx, vec![], |ui| {
            card_frame(ui, |ui| ui.label("x"));
        });
        assert!(
            crate::test_util::rect_fills(&shapes).contains(&p.bg),
            "{shapes:?}"
        );
    }

    #[test]
    fn what_sits_on_the_violet_is_the_chrome_text() {
        let mut p = seeded();
        p.chrome_text = crate::color::rgb(0x123456);
        let texts = painted_texts(&crate::Palettes::same(p), true, |ui| {
            badge(ui, "B", 28.0, p.gradient[1]);
            primary_button(ui, "Save", true);
            segmented(ui, &[("S", ""), ("T", "")], 0);
        });
        for t in ["B", "Save", "S"] {
            assert_eq!(color_of(&texts, t), p.chrome_text, "{t}");
        }
        let ctx = egui::Context::default();
        crate::install_visuals(&ctx, &crate::Palettes::same(p), egui::ThemePreference::Dark);
        let shapes = crate::test_util::shapes(&ctx, vec![], |ui| {
            switch(ui, true);
        });
        assert!(
            shapes
                .iter()
                .any(|s| matches!(s, egui::Shape::Circle(c) if c.fill == p.chrome_text)),
            "{shapes:?}"
        );
    }

    #[test]
    fn the_hover_fill_is_a_tint_of_the_palettes_text() {
        let mut p = seeded();
        p.text = crate::color::rgb(0x00ff00);
        let ctx = egui::Context::default();
        crate::install_visuals(&ctx, &crate::Palettes::same(p), egui::ThemePreference::Dark);
        let mut rect = egui::Rect::NOTHING;
        crate::test_util::frame(&ctx, vec![], |ui| {
            rect = icon_button(ui, icon::GEAR, "tip").rect;
        });
        let at = rect.center();
        crate::test_util::frame(&ctx, vec![crate::test_util::moved(at)], |ui| {
            icon_button(ui, icon::GEAR, "tip");
        });
        let shapes = crate::test_util::shapes(&ctx, vec![crate::test_util::moved(at)], |ui| {
            icon_button(ui, icon::GEAR, "tip");
        });
        let fills = crate::test_util::rect_fills(&shapes);
        assert!(fills.contains(&hover_tint(&p, false)), "{fills:?}");
        assert_eq!(hover_tint(&p, false).g(), hover_tint(&p, false).a());
        assert_eq!(hover_tint(&p, false).r(), 0);
    }

    #[test]
    fn readable_colors_reach_four_and_a_half_on_the_panel() {
        use crate::color::{contrast, rgb};
        for (theme, p) in [
            (
                egui::ThemePreference::Light,
                Palette::family(egui::Theme::Light),
            ),
            (
                egui::ThemePreference::Dark,
                Palette::family(egui::Theme::Dark),
            ),
        ] {
            let ctx = egui::Context::default();
            crate::install_visuals(&ctx, &crate::Palettes::family(), theme);
            crate::test_util::frame(&ctx, vec![], |ui| {
                for c in [rgb(0xffff00), rgb(0x3a246e), rgb(0x5adcff), Color32::RED] {
                    let r = readable(ui, c);
                    assert!(
                        contrast(r, p.panel) >= 4.5,
                        "{c:?} -> {r:?} on {:?}",
                        p.panel
                    );
                }
            });
        }
    }

    #[test]
    fn empty_choices_draw_nothing() {
        let ctx = egui::Context::default();
        let bare = crate::test_util::shapes(&ctx, vec![], |_| {});
        let shapes = crate::test_util::shapes(&ctx, vec![], |ui| {
            assert_eq!(segmented(ui, &[], 0), None);
            assert_eq!(icon_tabs(ui, &[], 0), None);
        });
        assert_eq!(shapes.len(), bare.len(), "{shapes:?}");
    }

    #[test]
    fn a_pill_is_filled_and_its_text_reads_on_it() {
        use crate::color::contrast;
        for p in [
            seeded(),
            Palette::family(egui::Theme::Dark),
            Palette::family(egui::Theme::Light),
        ] {
            let ctx = egui::Context::default();
            let theme = if p.dark {
                egui::ThemePreference::Dark
            } else {
                egui::ThemePreference::Light
            };
            crate::install_visuals(&ctx, &crate::Palettes::same(p), theme);
            for fill in [
                p.accent,
                p.gradient[1],
                p.success,
                p.warning,
                p.error,
                p.control,
                Color32::YELLOW,
            ] {
                let shapes = crate::test_util::shapes(&ctx, vec![], |ui| {
                    pill(ui, "3 new", fill);
                });
                assert!(crate::test_util::rect_fills(&shapes).contains(&fill));
                let ink = shapes
                    .iter()
                    .find_map(|s| match s {
                        egui::Shape::Text(t) if t.galley.text() == "3 new" => {
                            Some(t.fallback_color)
                        }
                        _ => None,
                    })
                    .expect("the text");
                assert!(contrast(ink, fill) >= 4.5, "{ink:?} on {fill:?}");
            }
        }
    }

    #[test]
    fn every_widget_draws_with_the_installed_palette() {
        let ctx = egui::Context::default();
        crate::install(
            &ctx,
            &crate::Palettes::family(),
            egui::ThemePreference::Dark,
        );
        let mut on = true;
        let mut text = String::from("query");
        frame(&ctx, vec![], |ui| {
            card(ui, icon::GEAR, "Title", Some("hint"), |ui| {
                switch_row(ui, "Switch", Some("tip"), &mut on);
                segmented(ui, &[(icon::SUN, "Light"), (icon::MOON, "Dark")], 0);
                primary_button(ui, "Save", true);
                danger_button(ui, "Delete", true);
                search_field(ui, &mut text, "Search");
                chip(ui, "chip", Color32::RED);
                pill(ui, "pill", Palette::of(ui).accent);
                list_row(ui, |ui| {
                    ui.label("row");
                });
            });
            empty_state(ui, icon::TRAY, "Nothing here");
            icon_tabs(
                ui,
                &[(icon::HOUSE, "Home", false), (icon::GEAR, "Settings", true)],
                0,
            );
            assert_eq!(
                accent_text(ui),
                Palette::family(egui::Theme::Dark).accent_text
            );
        });
    }
}
