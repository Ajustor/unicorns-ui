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
    v.error_fg_color = p.error;
    v.warn_fg_color = p.warning;
    v.code.bg_color = p.field;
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
    // Weak text is the text faded toward this fill, opaque: egui's own
    // weak text would be the text made translucent.
    v.widgets.noninteractive.weak_bg_fill = p.panel;
    v.weak_text_color = Some(egui::ecolor::tint_color_towards(p.text, p.panel));
    v.widgets.noninteractive.bg_fill = p.panel;
    v.widgets.noninteractive.bg_stroke = Stroke::new(HAIRLINE, p.border);
    // Icons and marks of widgets (a check, an arrow), strong text.
    v.widgets.noninteractive.fg_stroke.color = p.text_weak;
    for w in [
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.fg_stroke.color = p.text;
    }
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
/// `night`): always dark, the chrome's text, the colors of `p`.
///
/// The chrome being dark, a light `p` lends it the dark palette installed
/// beside it; a light palette alone (an app without a dark one) has its
/// surfaces taken from the chrome's and its accent lightened to be seen on
/// it.
pub fn chrome_style(ui: &mut egui::Ui, p: &Palette) {
    let base = if p.dark {
        *p
    } else {
        let dark = Palette::of_ctx(ui.ctx(), Theme::Dark);
        if dark.dark { dark } else { on_the_chrome(p) }
    };
    let v = ui.visuals_mut();
    *v = visuals(&Palette { dark: true, ..base });
    v.override_text_color = Some(p.chrome_text);
    v.weak_text_color = Some(egui::ecolor::tint_color_towards(
        p.chrome_text,
        v.widgets.noninteractive.weak_bg_fill,
    ));
    v.panel_fill = p.night;
    v.extreme_bg_color = p.night_deep;
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_fill = p.night_deep;
    v.widgets.inactive.bg_stroke = Stroke::new(HAIRLINE, p.field_border);
    v.widgets.hovered.weak_bg_fill = p.night_hover;
    v.widgets.hovered.bg_fill = p.night_deep;
    v.widgets.hovered.bg_stroke = Stroke::new(HAIRLINE, p.field_border);
    v.widgets.active.bg_stroke = Stroke::new(HAIRLINE, base.cyan);
    v.selection.stroke = Stroke::new(HAIRLINE, base.cyan);
    v.widgets.noninteractive.fg_stroke = Stroke::new(HAIRLINE, p.chrome_text_weak);
}

/// A light palette's colors made for the dark chrome.
fn on_the_chrome(p: &Palette) -> Palette {
    use crate::color::readable_on;
    Palette {
        dark: true,
        bg: p.night,
        panel: p.night,
        side: p.night,
        hover: p.night_hover,
        border: p.night_hover,
        field: p.night_deep,
        field_border: p.night_hover,
        control: p.night_hover,
        control_hover: p.night_hover,
        text: p.chrome_text,
        text_weak: p.chrome_text_weak,
        accent: readable_on(p.accent, p.night, 3.0),
        accent_text: readable_on(p.accent_text, p.night, 4.5),
        cyan: readable_on(p.cyan, p.night, 3.0),
        ..*p
    }
}

/// egui's fonts with the system's UI font first, then Phosphor's icons. An
/// app adds its own (a monospace font…) to what this returns and gives it
/// to [`install_with_fonts`].
///
/// Reads the system's font from disk: call it once, not every frame.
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

/// Install the look, once at startup: the kit's [`fonts`], then
/// [`install_visuals`].
///
/// It replaces the context's fonts and reads the system's font from disk:
/// an app with fonts of its own uses [`install_with_fonts`]; when the
/// palettes or the theme change later, call [`install_visuals`] alone.
pub fn install(ctx: &egui::Context, palettes: &Palettes, theme: ThemePreference) {
    install_with_fonts(ctx, palettes, theme, fonts());
}

/// [`install`] with the app's fonts: usually [`fonts`] with the app's own
/// added. Once at startup too.
pub fn install_with_fonts(
    ctx: &egui::Context,
    palettes: &Palettes,
    theme: ThemePreference,
    fonts: FontDefinitions,
) {
    ctx.set_fonts(fonts);
    install_visuals(ctx, palettes, theme);
}

/// Both themes' visuals, the theme preference, spacing and scroll bars,
/// and the palettes for [`Palette::of`]. Cheap, and never touches the
/// fonts: call it again whenever the palettes or the theme change.
///
/// It resets the spacing of every style: `item_spacing`, `button_padding`,
/// `interact_size.y` and the scroll bars' widths. An app with its own
/// spacing sets it after this call.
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

    /// Every palette color `p` could put in visuals, and the tints of the
    /// accent `visuals` makes.
    fn palette_colors(p: &Palette) -> Vec<Color32> {
        let mut c = vec![
            p.bg,
            p.panel,
            p.side,
            p.hover,
            p.border,
            p.field,
            p.field_border,
            p.control,
            p.control_hover,
            p.night,
            p.night_deep,
            p.night_hover,
            p.chrome_text,
            p.chrome_text_weak,
            p.close_hover,
            p.text,
            p.text_weak,
            p.accent,
            p.accent_text,
            p.cyan,
            p.error,
            p.warning,
            p.success,
        ];
        c.extend(p.gradient);
        c.extend([0.35, 0.5, 0.6].map(|t| p.accent.gamma_multiply(t)));
        c
    }

    #[test]
    fn visuals_leave_no_color_to_egui() {
        use crate::color::rgb;
        for p in [
            Palette::from_seed(rgb(0x272822), rgb(0xf8f8f2), rgb(0xa6e22e)),
            Palette::from_seed(rgb(0xffffff), rgb(0x1e1e1e), rgb(0x0066b8)),
        ] {
            let v = visuals(&p);
            assert_eq!(v.error_fg_color, p.error);
            assert_eq!(v.warn_fg_color, p.warning);
            assert_eq!(v.code.bg_color, p.field);
            let w = &v.widgets;
            assert_eq!(w.noninteractive.weak_bg_fill, p.panel);
            assert_eq!(w.noninteractive.bg_fill, p.panel);
            // Weak text: the text faded toward the panel.
            assert_eq!(
                v.weak_text_color(),
                egui::ecolor::tint_color_towards(p.text, p.panel)
            );
            assert_eq!(w.noninteractive.fg_stroke.color, p.text_weak);
            for state in [&w.inactive, &w.hovered, &w.active, &w.open] {
                assert_eq!(state.fg_stroke.color, p.text);
            }
        }
    }

    #[test]
    fn the_chrome_takes_the_given_palette_not_the_familys() {
        let seeded = Palette::from_seed(
            crate::color::rgb(0x272822),
            crate::color::rgb(0xf8f8f2),
            Color32::RED,
        );
        let mine = palette_colors(&seeded);
        let family: Vec<Color32> = palette_colors(&Palette::family(Theme::Dark))
            .into_iter()
            .filter(|c| !mine.contains(c))
            .collect();
        let ctx = egui::Context::default();
        let mut v = Visuals::default();
        crate::test_util::frame(&ctx, vec![], |ui| {
            chrome_style(ui, &seeded);
            v = ui.visuals().clone();
        });
        assert!(v.dark_mode);
        let w = &v.widgets;
        let shown = [
            ("selection fill", v.selection.bg_fill),
            ("selection stroke", v.selection.stroke.color),
            ("active fill", w.active.bg_fill),
            ("active weak fill", w.active.weak_bg_fill),
            ("active stroke", w.active.bg_stroke.color),
            ("hovered stroke", w.hovered.bg_stroke.color),
            ("noninteractive stroke", w.noninteractive.bg_stroke.color),
            ("hyperlink", v.hyperlink_color),
            ("window fill", v.window_fill),
            ("window stroke", v.window_stroke.color),
            ("faint fill", v.faint_bg_color),
        ];
        for (name, color) in shown {
            assert!(
                !family.contains(&color),
                "{name}: {color:?} is the family's"
            );
        }
        assert_eq!(v.hyperlink_color, Color32::RED);
    }

    #[test]
    fn a_light_palette_alone_gets_a_dark_chrome_it_can_be_read_on() {
        use crate::color::{contrast, rgb};
        let light = Palette::from_seed(rgb(0xffffff), rgb(0x1e1e1e), rgb(0x0066b8));
        let ctx = egui::Context::default();
        Palettes::same(light).store(&ctx);
        let mut v = Visuals::default();
        crate::test_util::frame(&ctx, vec![], |ui| {
            chrome_style(ui, &light);
            v = ui.visuals().clone();
        });
        assert!(v.dark_mode);
        assert!(contrast(v.hyperlink_color, light.night) >= 3.0);
        assert!(contrast(v.selection.stroke.color, light.night) >= 3.0);
        assert_eq!(v.extreme_bg_color, light.night_deep);
    }

    #[test]
    fn the_familys_light_chrome_is_its_dark_one() {
        let ctx = egui::Context::default();
        let mut on_light = Visuals::default();
        let mut on_dark = Visuals::default();
        crate::test_util::frame(&ctx, vec![], |ui| {
            ui.scope(|ui| {
                chrome_style(ui, &Palette::family(Theme::Light));
                on_light = ui.visuals().clone();
            });
            chrome_style(ui, &Palette::family(Theme::Dark));
            on_dark = ui.visuals().clone();
        });
        assert_eq!(on_light.selection, on_dark.selection);
        assert_eq!(on_light.widgets.active, on_dark.widgets.active);
        assert_eq!(on_light.hyperlink_color, on_dark.hyperlink_color);
    }

    #[test]
    fn install_sets_both_themes_and_stores_the_palettes() {
        let ctx = egui::Context::default();
        let mut ps = Palettes::family();
        ps.dark.panel = Color32::RED;
        install(&ctx, &ps, ThemePreference::Dark);
        assert_eq!(ctx.global_style().visuals.panel_fill, Color32::RED);
        assert_eq!(Palette::of_ctx(&ctx, Theme::Dark).panel, Color32::RED);
        ctx.set_theme(ThemePreference::Light);
        assert_eq!(ctx.global_style().visuals.panel_fill, ps.light.panel);
    }

    /// Whether `ctx`'s fonts, after a frame, have the font `name`.
    fn has_font(ctx: &egui::Context, name: &str) -> bool {
        crate::test_util::frame(ctx, vec![], |_| {});
        ctx.fonts(|f| f.definitions().font_data.contains_key(name))
    }

    /// The kit's fonts with one of the app's, `mine`.
    fn fonts_with_mine() -> FontDefinitions {
        let mut f = fonts();
        let icons = f
            .font_data
            .iter()
            .find(|(k, _)| k.contains("phosphor"))
            .map(|(_, v)| v.clone())
            .expect("the icons");
        f.font_data.insert("mine".into(), icons);
        f.families
            .entry(FontFamily::Monospace)
            .or_default()
            .push("mine".into());
        f
    }

    #[test]
    fn install_with_fonts_keeps_the_apps_fonts() {
        let ctx = egui::Context::default();
        install_with_fonts(
            &ctx,
            &Palettes::family(),
            ThemePreference::Dark,
            fonts_with_mine(),
        );
        assert!(has_font(&ctx, "mine"));
        assert!(Palette::of_ctx(&ctx, Theme::Dark) == Palette::family(Theme::Dark));
    }

    #[test]
    fn install_visuals_leaves_the_fonts_alone() {
        let ctx = egui::Context::default();
        ctx.set_fonts(fonts_with_mine());
        assert!(has_font(&ctx, "mine"));
        let mut ps = Palettes::family();
        ps.dark.panel = Color32::RED;
        install_visuals(&ctx, &ps, ThemePreference::Dark);
        assert!(has_font(&ctx, "mine"));
        assert_eq!(ctx.global_style().visuals.panel_fill, Color32::RED);
    }

    #[test]
    fn fonts_have_the_icons() {
        let f = fonts();
        assert!(f.font_data.keys().any(|k| k.contains("phosphor")));
    }
}
