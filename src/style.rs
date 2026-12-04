//! egui's look from a palette: visuals, the chrome's style, fonts.

use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Theme, ThemePreference,
    Visuals,
};

use crate::HAIRLINE;
use crate::palette::{Palette, Palettes};

/// egui's visuals for `p`: browsing's and sending's, colors from the palette.
pub fn visuals(p: &Palette) -> Visuals {
    let mut v = if p.dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    let radius = CornerRadius::same(8);
    v.panel_fill = p.panel;
    v.window_fill = p.panel;
    v.extreme_bg_color = p.field;
    v.faint_bg_color = p.hover;
    v.window_stroke = Stroke::new(HAIRLINE, p.border);
    v.override_text_color = Some(p.text);
    v.hyperlink_color = p.accent;
    v.selection.bg_fill = p.accent.gamma_multiply(0.35);
    v.selection.stroke = Stroke::new(HAIRLINE, p.accent);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = radius;
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.corner_radius = radius;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(HAIRLINE, p.border);
    v.widgets.inactive.weak_bg_fill = p.hover;
    v.widgets.inactive.bg_fill = p.hover;
    v.widgets.hovered.weak_bg_fill = p.hover;
    v.widgets.hovered.bg_fill = p.hover;
    v.widgets.hovered.bg_stroke = Stroke::new(HAIRLINE, p.accent.gamma_multiply(0.6));
    v.widgets.active.weak_bg_fill = p.accent.gamma_multiply(0.5);
    v.widgets.active.bg_fill = p.accent.gamma_multiply(0.5);
    if !p.dark {
        v.widgets.inactive.bg_stroke = Stroke::new(HAIRLINE, p.field_border);
    }
    v
}

/// The style of what is drawn on the chrome (the title bar's gradient,
/// `night`): always dark, the chrome's text.
pub fn chrome_style(ui: &mut egui::Ui, p: &Palette) {
    let v = ui.visuals_mut();
    *v = visuals(&Palette {
        dark: true,
        ..Palette::family(Theme::Dark)
    });
    v.override_text_color = Some(p.chrome_text);
    v.panel_fill = p.night;
    v.extreme_bg_color = p.night_deep;
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_fill = p.night_deep;
    v.widgets.inactive.bg_stroke = Stroke::new(HAIRLINE, p.field_border);
    v.widgets.hovered.weak_bg_fill = p.night_hover;
    v.widgets.hovered.bg_fill = p.night_deep;
    v.widgets.hovered.bg_stroke = Stroke::new(HAIRLINE, p.field_border);
    v.widgets.active.bg_stroke = Stroke::new(HAIRLINE, p.cyan);
    v.selection.stroke = Stroke::new(HAIRLINE, p.cyan);
    v.widgets.noninteractive.fg_stroke = Stroke::new(HAIRLINE, p.chrome_text_weak);
}

/// egui's fonts with the system's UI font first, then Phosphor's icons. An
/// app adds its own (a monospace font…) to what this returns.
pub fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    match crate::system_font::load() {
        Some((path, bytes)) => {
            log::info!("font: {}", path.display());
            fonts.font_data.insert(
                "system".into(),
                std::sync::Arc::new(FontData::from_owned(bytes)),
            );
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .insert(0, "system".into());
        }
        None => log::warn!("font: no system interface font, egui's own is used"),
    }
    egui_phosphor::add_to_fonts(&mut fonts, egui_phosphor::Variant::Regular);
    fonts
}

/// Install the look: fonts, both themes' visuals, the theme preference,
/// spacing and scroll bars, and the palettes for [`Palette::of`]. Call once
/// at startup, and again when the palettes change (no need to call
/// `set_fonts` again then: use [`install_visuals`]).
pub fn install(ctx: &egui::Context, palettes: &Palettes, theme: ThemePreference) {
    ctx.set_fonts(fonts());
    install_visuals(ctx, palettes, theme);
}

/// Everything [`install`] does but the fonts.
pub fn install_visuals(ctx: &egui::Context, palettes: &Palettes, theme: ThemePreference) {
    ctx.set_visuals_of(Theme::Dark, visuals(&palettes.dark));
    ctx.set_visuals_of(Theme::Light, visuals(&palettes.light));
    ctx.set_theme(theme);
    ctx.all_styles_mut(|s| {
        s.spacing.button_padding = egui::vec2(8.0, 4.0);
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.interact_size.y = 24.0;
        s.spacing.scroll.floating_width = 6.0;
        s.spacing.scroll.bar_width = 12.0;
    });
    palettes.store(ctx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visuals_take_the_palette() {
        let p = Palette::family(Theme::Dark);
        let v = visuals(&p);
        assert!(v.dark_mode);
        assert_eq!(v.panel_fill, p.panel);
        assert_eq!(v.extreme_bg_color, p.field);
        assert_eq!(v.override_text_color, Some(p.text));
        assert_eq!(v.selection.stroke.color, p.accent);
        assert_eq!(v.widgets.inactive.corner_radius, CornerRadius::same(8));
        assert!(!visuals(&Palette::family(Theme::Light)).dark_mode);
    }

    #[test]
    fn install_sets_both_themes_and_stores_the_palettes() {
        let ctx = egui::Context::default();
        let mut ps = Palettes::family();
        ps.dark.panel = Color32::RED;
        install(&ctx, &ps, ThemePreference::Dark);
        assert_eq!(ctx.style().visuals.panel_fill, Color32::RED);
        assert_eq!(Palette::of_ctx(&ctx, Theme::Dark).panel, Color32::RED);
        ctx.set_theme(ThemePreference::Light);
        assert_eq!(ctx.style().visuals.panel_fill, ps.light.panel);
    }

    #[test]
    fn fonts_have_the_icons() {
        let f = fonts();
        assert!(f.font_data.keys().any(|k| k.contains("phosphor")));
    }
}
