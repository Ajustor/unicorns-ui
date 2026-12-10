//! The colors of an app, by role. The family's (night purple and cyan) are
//! the default; an app changes any of them, or derives a whole palette from
//! three seed colors.

use egui::{Color32, Theme};

use crate::color::{mix, rgb};

/// Text on the chrome (the title bar's gradient, `night`).
pub const CHROME_TEXT: Color32 = rgb(0xe9e4ff);
pub const CHROME_TEXT_WEAK: Color32 = rgb(0xb9b0d8);

/// The colors of an app, by role.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    /// Whether this palette is for a dark theme.
    pub dark: bool,
    // Surfaces
    /// The main content: the editor, the page.
    pub bg: Color32,
    /// Panels and dialogs.
    pub panel: Color32,
    /// Side bars.
    pub side: Color32,
    /// A row or a button under the pointer.
    pub hover: Color32,
    pub border: Color32,
    /// Text fields.
    pub field: Color32,
    pub field_border: Color32,
    /// Buttons and choices inside a card, and under the pointer.
    pub control: Color32,
    pub control_hover: Color32,
    // Chrome: the title bar and what sits on it
    /// The title bar, left to right.
    pub gradient: [Color32; 3],
    /// Active tab on the gradient, toolbars.
    pub night: Color32,
    /// Fields on the chrome, status bar.
    pub night_deep: Color32,
    pub night_hover: Color32,
    pub chrome_text: Color32,
    pub chrome_text_weak: Color32,
    /// The window's close button under the pointer, on the chrome.
    pub close_hover: Color32,
    // Text and accents
    pub text: Color32,
    pub text_weak: Color32,
    /// Selection, links, focus.
    pub accent: Color32,
    /// The accent as text, readable on `panel`.
    pub accent_text: Color32,
    /// The second accent: marks, dots, the dragged tab's bar, the chrome's
    /// focus. The family's cyan; a seeded palette's accent.
    pub cyan: Color32,
    // Meaning
    pub error: Color32,
    pub warning: Color32,
    pub success: Color32,
}

const GRADIENT: [Color32; 3] = [rgb(0x3a246e), rgb(0x5b3fa6), rgb(0x2a86a8)];
const NIGHT: Color32 = rgb(0x241a3d);
const NIGHT_DEEP: Color32 = rgb(0x171126);
const NIGHT_HOVER: Color32 = rgb(0x3a2c63);
/// The close button's red, as on Windows.
const CLOSE_HOVER: Color32 = rgb(0xc42b1c);

impl Palette {
    /// The family's colors: browsingUnicorns' and sendingUnicorns'.
    pub fn family(theme: Theme) -> Self {
        let chrome = |p: Self| Self {
            gradient: GRADIENT,
            night: NIGHT,
            night_deep: NIGHT_DEEP,
            night_hover: NIGHT_HOVER,
            chrome_text: CHROME_TEXT,
            chrome_text_weak: CHROME_TEXT_WEAK,
            close_hover: CLOSE_HOVER,
            ..p
        };
        match theme {
            Theme::Dark => chrome(Self {
                dark: true,
                bg: NIGHT,
                panel: rgb(0x1c1430),
                side: rgb(0x181129),
                hover: rgb(0x2a1f47),
                border: rgb(0x2f2350),
                field: rgb(0x140e24),
                field_border: rgb(0x3f3270),
                control: rgb(0x33285a),
                control_hover: rgb(0x3d3068),
                text: rgb(0xece7ff),
                text_weak: CHROME_TEXT_WEAK,
                accent: rgb(0x5adcff),
                accent_text: rgb(0xc4b5ff),
                cyan: rgb(0x5adcff),
                error: rgb(0xf28b82),
                warning: rgb(0xfdd663),
                success: rgb(0x81c995),
                ..Self::placeholder()
            }),
            Theme::Light => {
                let text = rgb(0x241b3d);
                let panel = rgb(0xfaf8ff);
                chrome(Self {
                    dark: false,
                    bg: Color32::WHITE,
                    panel,
                    side: rgb(0xf2eefc),
                    hover: rgb(0xefeaff),
                    border: rgb(0xe6e0f5),
                    field: Color32::WHITE,
                    field_border: rgb(0xe0d9f3),
                    control: rgb(0xefeaff),
                    control_hover: rgb(0xe4dcff),
                    text,
                    text_weak: mix(text, panel, 0.35),
                    accent: rgb(0x5b3fa6),
                    accent_text: rgb(0x5b3fa6),
                    cyan: rgb(0x0b6e8c),
                    error: rgb(0xc42b1c),
                    warning: rgb(0x9a6700),
                    success: rgb(0x1e7a3c),
                    ..Self::placeholder()
                })
            }
        }
    }

    /// A palette from three seed colors: the background, the text and the
    /// accent. Surfaces are mixed from the background (lighter or darker as
    /// it is dark or light); the chrome stays dark, its gradient the accent
    /// darkened until the chrome's text reads on it.
    pub fn from_seed(bg: Color32, fg: Color32, accent: Color32) -> Self {
        use crate::color::{darken_until, perceived, readable_on};
        let dark = perceived(bg) < 0.5;
        let (toward, away) = if dark {
            (Color32::WHITE, Color32::BLACK)
        } else {
            (Color32::BLACK, Color32::WHITE)
        };
        let panel = mix(bg, away, 0.12);
        let gradient = [0.55, 0.30, 0.45]
            .map(|t| darken_until(mix(accent, Color32::BLACK, t), CHROME_TEXT, 4.5));
        let night = darken_until(mix(gradient[0], Color32::BLACK, 0.35), CHROME_TEXT, 4.5);
        let family = Self::family(if dark { Theme::Dark } else { Theme::Light });
        Self {
            dark,
            bg,
            panel,
            side: mix(bg, away, 0.20),
            hover: mix(bg, toward, 0.08),
            border: mix(bg, toward, 0.14),
            field: mix(bg, away, 0.30),
            field_border: mix(bg, toward, 0.22),
            control: mix(bg, toward, 0.12),
            control_hover: mix(bg, toward, 0.18),
            gradient,
            night,
            night_deep: mix(night, Color32::BLACK, 0.35),
            night_hover: mix(night, Color32::WHITE, 0.12),
            chrome_text: CHROME_TEXT,
            chrome_text_weak: CHROME_TEXT_WEAK,
            // The chrome stays dark: the family's red, the chrome's text
            // kept readable on it.
            close_hover: darken_until(family.close_hover, CHROME_TEXT, 4.5),
            text: fg,
            // Faded toward the background, but still read on panels.
            text_weak: readable_on(mix(fg, bg, 0.40), panel, 3.0),
            accent,
            accent_text: readable_on(accent, panel, 4.5),
            // The second accent: the accent itself, readable on panels as
            // an icon or a mark (3:1).
            cyan: readable_on(accent, panel, 3.0),
            error: family.error,
            warning: family.warning,
            success: family.success,
        }
    }

    /// The palette installed for `theme` (the family's if none was).
    pub fn of_ctx(ctx: &egui::Context, theme: Theme) -> Self {
        ctx.data(|d| d.get_temp::<Palettes>(palettes_id()))
            .map_or_else(|| Self::family(theme), |ps| *ps.get(theme))
    }

    /// The palette of the theme `ui` is drawn with.
    pub fn of(ui: &egui::Ui) -> Self {
        let theme = if ui.visuals().dark_mode {
            Theme::Dark
        } else {
            Theme::Light
        };
        Self::of_ctx(ui.ctx(), theme)
    }

    /// Every field black: only a base for struct update syntax, every
    /// field being set by the caller.
    const fn placeholder() -> Self {
        let k = Color32::BLACK;
        Self {
            dark: true,
            bg: k,
            panel: k,
            side: k,
            hover: k,
            border: k,
            field: k,
            field_border: k,
            control: k,
            control_hover: k,
            gradient: [k; 3],
            night: k,
            night_deep: k,
            night_hover: k,
            chrome_text: k,
            chrome_text_weak: k,
            close_hover: k,
            text: k,
            text_weak: k,
            accent: k,
            accent_text: k,
            cyan: k,
            error: k,
            warning: k,
            success: k,
        }
    }
}

/// The palettes of the dark and the light theme; egui shows the one of the
/// theme in use.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palettes {
    pub dark: Palette,
    pub light: Palette,
}

impl Palettes {
    /// The family's, following the system's theme.
    pub fn family() -> Self {
        Self {
            dark: Palette::family(Theme::Dark),
            light: Palette::family(Theme::Light),
        }
    }

    /// One palette whatever the theme (an app's own colors).
    pub fn same(palette: Palette) -> Self {
        Self {
            dark: palette,
            light: palette,
        }
    }

    /// Keep them in `ctx`'s data, for [`Palette::of`].
    pub fn store(&self, ctx: &egui::Context) {
        ctx.data_mut(|d| d.insert_temp(palettes_id(), *self));
    }

    pub fn get(&self, theme: Theme) -> &Palette {
        match theme {
            Theme::Dark => &self.dark,
            Theme::Light => &self.light,
        }
    }
}

fn palettes_id() -> egui::Id {
    egui::Id::unique("unicorns-ui palettes")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::contrast;

    fn check_readable(p: &Palette) {
        let pairs = [
            ("text/bg", p.text, p.bg),
            ("text/panel", p.text, p.panel),
            ("text/side", p.text, p.side),
            ("accent_text/panel", p.accent_text, p.panel),
            ("chrome_text/night", p.chrome_text, p.night),
            ("chrome_text/night_deep", p.chrome_text, p.night_deep),
        ];
        for (name, fg, bg) in pairs {
            assert!(contrast(fg, bg) >= 4.5, "{name}: {:.2}", contrast(fg, bg));
        }
        // Text sits on the first two stops (4.5:1); the cyan end only carries
        // the window buttons' icons, where WCAG 1.4.11 asks 3:1.
        for (i, stop) in p.gradient.iter().enumerate() {
            let min = if i == 2 { 3.0 } else { 4.5 };
            assert!(
                contrast(p.chrome_text, *stop) >= min,
                "chrome_text/gradient[{i}]"
            );
        }
        assert!(contrast(p.text_weak, p.panel) >= 3.0, "text_weak/panel");
    }

    #[test]
    fn family_palettes_are_readable() {
        check_readable(&Palette::family(Theme::Dark));
        check_readable(&Palette::family(Theme::Light));
    }

    #[test]
    fn family_keeps_browsing_and_sending_colors() {
        let d = Palette::family(Theme::Dark);
        assert!(d.dark);
        assert_eq!(d.gradient, [rgb(0x3a246e), rgb(0x5b3fa6), rgb(0x2a86a8)]);
        assert_eq!(d.panel, rgb(0x1c1430));
        assert_eq!(d.accent, rgb(0x5adcff));
        let l = Palette::family(Theme::Light);
        assert!(!l.dark);
        assert_eq!(l.panel, rgb(0xfaf8ff));
        assert_eq!(l.accent, rgb(0x5b3fa6));
        // The chrome is dark in both.
        assert_eq!(l.night, d.night);
    }

    #[test]
    fn palettes_pair_dark_and_light() {
        let ps = Palettes::family();
        assert!(ps.dark.dark && !ps.light.dark);
        assert_eq!(ps.get(Theme::Light).panel, ps.light.panel);
        let one = Palettes::same(Palette::family(Theme::Dark));
        assert_eq!(one.light.panel, one.dark.panel);
    }

    /// Coding Unicorns' presets: (bg, fg, accent).
    const PRESETS: [([u8; 3], [u8; 3], [u8; 3]); 5] = [
        ([30, 30, 30], [212, 212, 212], [0, 122, 204]),
        ([39, 40, 34], [248, 248, 242], [166, 226, 46]),
        ([0, 43, 54], [131, 148, 150], [38, 139, 210]),
        ([40, 44, 52], [171, 178, 191], [97, 175, 239]),
        ([246, 246, 246], [40, 40, 40], [0, 103, 184]),
    ];

    fn c([r, g, b]: [u8; 3]) -> Color32 {
        Color32::from_rgb(r, g, b)
    }

    #[test]
    fn seeds_give_readable_derived_colors() {
        for (bg, fg, accent) in PRESETS {
            let p = Palette::from_seed(c(bg), c(fg), c(accent));
            assert_eq!(p.bg, c(bg));
            assert_eq!(p.text, c(fg));
            assert_eq!(p.accent, c(accent));
            assert!(contrast(p.accent_text, p.panel) >= 4.5, "{bg:?}");
            for stop in p.gradient {
                assert!(contrast(p.chrome_text, stop) >= 4.5, "{bg:?} gradient");
            }
            assert!(contrast(p.chrome_text, p.night) >= 4.5, "{bg:?} night");
        }
    }

    #[test]
    fn seeded_presets_are_readable() {
        // Monokai, Solarized dark, a light one: (bg, fg, accent).
        let presets = [
            (rgb(0x272822), rgb(0xf8f8f2), rgb(0xa6e22e)),
            (rgb(0x002b36), rgb(0x839496), rgb(0x268bd2)),
            (rgb(0xffffff), rgb(0x1e1e1e), rgb(0x0066b8)),
        ];
        for (bg, fg, accent) in presets {
            let p = Palette::from_seed(bg, fg, accent);
            assert!(contrast(p.text_weak, p.panel) >= 3.0, "{bg:?} text_weak");
            check_readable(&p);
        }
    }

    #[test]
    fn a_light_seed_gives_a_light_palette() {
        let p = Palette::from_seed(c([246, 246, 246]), c([40, 40, 40]), c([0, 103, 184]));
        assert!(!p.dark);
        let d = Palette::from_seed(c([30, 30, 30]), c([212, 212, 212]), c([0, 122, 204]));
        assert!(d.dark);
    }

    #[test]
    fn the_gradient_keeps_the_accent_hue() {
        // Green accent (Monokai): green stays the strongest channel.
        let p = Palette::from_seed(c([39, 40, 34]), c([248, 248, 242]), c([166, 226, 46]));
        for stop in p.gradient {
            assert!(stop.g() >= stop.r() && stop.g() >= stop.b(), "{stop:?}");
        }
    }

    #[test]
    fn the_seed_cyan_follows_the_accent() {
        let red = Palette::from_seed(c([39, 40, 34]), c([248, 248, 242]), Color32::RED);
        assert_ne!(red.cyan, Palette::family(Theme::Dark).cyan);
        assert!(red.cyan.r() > red.cyan.b(), "{:?}", red.cyan);
        assert!(contrast(red.cyan, red.panel) >= 3.0);
        // The family's stays.
        assert_eq!(Palette::family(Theme::Dark).cyan, rgb(0x5adcff));
        assert_eq!(Palette::family(Theme::Light).cyan, rgb(0x0b6e8c));
    }

    #[test]
    fn of_reads_back_the_installed_palette() {
        let ctx = egui::Context::default();
        let mut mine = Palette::family(Theme::Dark);
        mine.accent = Color32::RED;
        Palettes::same(mine).store(&ctx);
        assert_eq!(Palette::of_ctx(&ctx, Theme::Dark).accent, Color32::RED);
        // Nothing stored: the family's.
        let other = egui::Context::default();
        assert_eq!(
            Palette::of_ctx(&other, Theme::Light),
            Palette::family(Theme::Light)
        );
    }
}
