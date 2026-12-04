//! The colors of an app, by role. The family's (night purple and cyan) are
//! the default; an app changes any of them, or derives a whole palette from
//! three seed colors.

use egui::{Color32, Theme};

use crate::color::{contrast, mix, rgb};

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
    // Text and accents
    pub text: Color32,
    pub text_weak: Color32,
    /// Selection, links, focus.
    pub accent: Color32,
    /// The accent as text, readable on `panel`.
    pub accent_text: Color32,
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

    pub fn get(&self, theme: Theme) -> &Palette {
        match theme {
            Theme::Dark => &self.dark,
            Theme::Light => &self.light,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
