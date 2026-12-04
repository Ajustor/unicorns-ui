//! Color math: mixing, luminance and WCAG contrast.

use egui::Color32;

/// A color from a `0xRRGGBB` literal.
pub const fn rgb(hex: u32) -> Color32 {
    let [_, r, g, b] = hex.to_be_bytes();
    Color32::from_rgb(r, g, b)
}

/// Per-channel linear interpolation from `a` to `b`; `t` is clamped to
/// [0, 1]. Alpha is dropped (opaque result).
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

/// Perceived brightness in [0, 1] (the weights of Rec. 601): below 0.5 a
/// background is dark.
pub fn perceived(c: Color32) -> f32 {
    (0.299 * f32::from(c.r()) + 0.587 * f32::from(c.g()) + 0.114 * f32::from(c.b())) / 255.0
}

/// Relative luminance (WCAG 2), alpha ignored.
pub fn luminance(c: Color32) -> f32 {
    let channel = |v: u8| {
        let v = f32::from(v) / 255.0;
        if v <= 0.040_45 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

/// WCAG contrast ratio between two opaque colors (1 to 21).
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// `fg`, mixed toward white on a dark `bg` (black on a light one) until it
/// reaches `min` contrast with `bg`.
pub fn readable_on(fg: Color32, bg: Color32, min: f32) -> Color32 {
    let toward = if perceived(bg) < 0.5 {
        Color32::WHITE
    } else {
        Color32::BLACK
    };
    (0..=20)
        .map(|i| mix(fg, toward, i as f32 / 20.0))
        .find(|c| contrast(*c, bg) >= min)
        .unwrap_or(toward)
}

/// `c` darkened (mixed toward black) until `text` reaches `min` contrast on
/// it; the hue is kept.
pub fn darken_until(c: Color32, text: Color32, min: f32) -> Color32 {
    (0..=20)
        .map(|i| mix(c, Color32::BLACK, i as f32 / 20.0))
        .find(|c| contrast(text, *c) >= min)
        .unwrap_or(Color32::BLACK)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rgb_reads_a_hex_literal() {
        assert_eq!(rgb(0x5adcff), Color32::from_rgb(0x5a, 0xdc, 0xff));
    }

    #[test]
    fn mix_interpolates_and_clamps() {
        let (a, b) = (Color32::BLACK, Color32::WHITE);
        assert_eq!(mix(a, b, 0.0), a);
        assert_eq!(mix(a, b, 1.0), b);
        assert_eq!(mix(a, b, 0.5), Color32::from_rgb(128, 128, 128));
        assert_eq!(mix(a, b, 3.0), b);
    }

    #[test]
    fn contrast_follows_wcag() {
        assert!((contrast(Color32::BLACK, Color32::WHITE) - 21.0).abs() < 0.01);
        assert!((contrast(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 0.01);
        // #767676 on white is the classic 4.54:1.
        assert!((contrast(rgb(0x767676), Color32::WHITE) - 4.54).abs() < 0.02);
    }

    #[test]
    fn readable_on_moves_away_from_the_background_until_it_reads() {
        let bg = rgb(0x1c1430);
        let dim = rgb(0x3a246e);
        let fixed = readable_on(dim, bg, 4.5);
        assert!(contrast(fixed, bg) >= 4.5);
        // Already readable: unchanged.
        assert_eq!(readable_on(Color32::WHITE, bg, 4.5), Color32::WHITE);
        let light_bg = Color32::WHITE;
        assert!(contrast(readable_on(rgb(0x5adcff), light_bg, 4.5), light_bg) >= 4.5);
    }

    #[test]
    fn darken_until_keeps_the_hue() {
        let text = rgb(0xe9e4ff);
        let c = darken_until(rgb(0x5adcff), text, 4.5);
        assert!(contrast(text, c) >= 4.5);
        // Blue stays the strongest channel.
        assert!(c.b() >= c.g() && c.g() >= c.r());
    }

    #[test]
    fn perceived_tells_dark_from_light() {
        assert!(perceived(rgb(0x1e1e1e)) < 0.5);
        assert!(perceived(rgb(0xf6f6f6)) > 0.5);
    }
}
