//! The title bar: the gradient, the app's icon, what the app puts in it,
//! and the window's buttons. Its empty space moves the window (double
//! click: maximize or restore).

use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{Color32, Painter, Rect, Sense, TextureHandle, ViewportCommand};
use egui_phosphor::regular as icon;

use crate::palette::Palette;

/// Room left of the content for macOS's window buttons, drawn by the system
/// over the bar.
pub const MACOS_BUTTONS: f32 = 72.0;
/// Width of the window's buttons (Windows, Linux).
pub const WINDOW_BUTTONS: f32 = 3.0 * 46.0;

/// The window buttons' tooltips, for apps with translations.
#[derive(Debug, Clone, Copy)]
pub struct WindowLabels {
    pub close: &'static str,
    pub maximize: &'static str,
    pub restore: &'static str,
    pub minimize: &'static str,
}

impl Default for WindowLabels {
    fn default() -> Self {
        Self {
            close: "Close",
            maximize: "Maximize",
            restore: "Restore",
            minimize: "Minimize",
        }
    }
}

/// The title bar, drawn in a top panel without margins.
#[derive(Debug)]
pub struct TitleBar<'a> {
    palette: &'a Palette,
    icon: Option<egui::load::SizedTexture>,
    height: f32,
    labels: WindowLabels,
}

impl<'a> TitleBar<'a> {
    pub fn new(palette: &'a Palette) -> Self {
        Self {
            palette,
            icon: None,
            height: 36.0,
            labels: WindowLabels::default(),
        }
    }

    /// The app's icon, at the bar's left.
    pub fn icon(mut self, icon: Option<&'a TextureHandle>) -> Self {
        self.icon = icon.map(egui::load::SizedTexture::from_handle);
        self
    }

    pub fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub fn labels(mut self, labels: WindowLabels) -> Self {
        self.labels = labels;
        self
    }

    /// Draw the bar across `ui`, `content` in the room between the icon and
    /// the window's buttons, in the chrome's style.
    pub fn show<R>(self, ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let rect = Rect::from_min_size(
            ui.max_rect().min,
            egui::vec2(ui.max_rect().width(), self.height),
        );
        ui.painter()
            .add(gradient_mesh(rect, &self.palette.gradient));
        // Sensed first: the widgets drawn after get their own clicks.
        drag_window_by(ui, rect);
        let mut bar = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        crate::style::chrome_style(&mut bar, self.palette);
        if cfg!(target_os = "macos") {
            bar.add_space(MACOS_BUTTONS);
        } else {
            bar.add_space(10.0);
        }
        if let Some(icon) = self.icon {
            bar.add(egui::Image::new(icon).fit_to_exact_size(egui::vec2(18.0, 18.0)));
            bar.add_space(6.0);
        }
        let buttons = if cfg!(target_os = "macos") {
            0.0
        } else {
            WINDOW_BUTTONS
        };
        let room = Rect::from_min_max(
            egui::pos2(bar.cursor().left(), rect.top()),
            egui::pos2(rect.right() - buttons, rect.bottom()),
        );
        let mut middle = bar.new_child(
            egui::UiBuilder::new()
                .max_rect(room)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        // What the app puts there stops short of the window's buttons.
        middle.set_clip_rect(room.intersect(ui.clip_rect()));
        let out = content(&mut middle);
        if !cfg!(target_os = "macos") {
            let right =
                Rect::from_min_max(egui::pos2(rect.right() - buttons, rect.top()), rect.max);
            let mut ui_buttons = bar.new_child(
                egui::UiBuilder::new()
                    .max_rect(right)
                    .layout(egui::Layout::right_to_left(egui::Align::Center)),
            );
            window_buttons(&mut ui_buttons, self.palette, &self.labels);
        }
        ui.allocate_rect(rect, Sense::hover());
        out
    }
}

/// The gradient over `rect`, left to right through `stops`: one stop
/// fills it, none leaves it empty.
pub fn gradient_mesh(rect: Rect, stops: &[Color32]) -> Mesh {
    let mut mesh = Mesh::default();
    let stops = match stops {
        [] => return mesh,
        [one] => &[*one, *one],
        many => many,
    };
    let last = stops.len() - 1;
    for (i, color) in stops.iter().enumerate() {
        let x = egui::lerp(rect.left()..=rect.right(), i as f32 / last as f32);
        for y in [rect.top(), rect.bottom()] {
            mesh.vertices.push(Vertex {
                pos: egui::pos2(x, y),
                uv: WHITE_UV,
                color: *color,
            });
        }
    }
    for i in 0..last as u32 {
        let (tl, bl, tr, br) = (2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 3);
        mesh.add_triangle(tl, bl, tr);
        mesh.add_triangle(tr, bl, br);
    }
    mesh
}

/// Paint the gradient over `rect`.
pub fn paint_gradient(painter: &Painter, rect: Rect, stops: &[Color32]) {
    painter.add(gradient_mesh(rect, stops));
}

/// `rect`, sensed under what is drawn over it: dragged, it moves the
/// window; double-clicked, it maximizes or restores it.
pub fn drag_window_by(ui: &egui::Ui, rect: Rect) {
    let bar = ui.interact(
        rect,
        ui.scope_id().with("title bar"),
        Sense::click_and_drag(),
    );
    if bar.double_clicked() {
        let maximized = ui.ctx().input(|i| i.viewport().maximized == Some(true));
        ui.ctx()
            .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    } else if bar.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

/// Close, maximize or restore, minimize (right to left), as tall as `ui`.
pub fn window_buttons(ui: &mut egui::Ui, p: &Palette, labels: &WindowLabels) {
    let ctx = ui.ctx().clone();
    let maximized = ctx.input(|i| i.viewport().maximized == Some(true));
    ui.spacing_mut().item_spacing.x = 0.0;
    let height = ui.available_height().max(30.0);
    let text = p.chrome_text;
    let mut button = |glyph: &str, tip: &str, danger: bool| {
        let (rect, response) = ui.allocate_exact_size(egui::vec2(46.0, height), Sense::click());
        if response.hovered() {
            let fill = if danger {
                p.close_hover
            } else {
                chrome_hover(p)
            };
            ui.painter().rect_filled(rect, 0.0, fill);
        }
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            glyph,
            egui::FontId::proportional(15.0),
            text,
        );
        response.on_hover_text(tip).clicked()
    };
    if button(icon::X, labels.close, true) {
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }
    let (glyph, tip) = if maximized {
        (icon::COPY_SIMPLE, labels.restore)
    } else {
        (icon::SQUARE, labels.maximize)
    };
    if button(glyph, tip, false) {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    }
    if button(icon::MINUS, labels.minimize, false) {
        ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
    }
}

/// A window button under the pointer: a see-through tint of the chrome's
/// text over the gradient.
fn chrome_hover(p: &Palette) -> Color32 {
    p.chrome_text.gamma_multiply(36.0 / 255.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::{SCREEN, frame};

    #[test]
    fn content_gets_the_room_between_icon_and_buttons() {
        let ctx = egui::Context::default();
        let p = Palette::family(egui::Theme::Dark);
        let mut room = Rect::NOTHING;
        frame(&ctx, vec![], |ui| {
            let top = ui.cursor().top();
            TitleBar::new(&p).show(ui, |ui| room = ui.max_rect());
            assert_eq!(ui.cursor().top(), top + 36.0 + ui.spacing().item_spacing.y);
        });
        assert!(room.left() > SCREEN.left());
        if cfg!(target_os = "macos") {
            assert!(room.left() >= MACOS_BUTTONS);
        } else {
            assert!(
                room.right() <= SCREEN.right() - WINDOW_BUTTONS + 1.0,
                "{room:?}"
            );
        }
    }

    #[test]
    fn content_is_clipped_to_its_room() {
        let ctx = egui::Context::default();
        let p = Palette::family(egui::Theme::Dark);
        let (mut room, mut clip) = (Rect::NOTHING, Rect::NOTHING);
        frame(&ctx, vec![], |ui| {
            TitleBar::new(&p).show(ui, |ui| {
                room = ui.max_rect();
                clip = ui.clip_rect();
            });
        });
        assert!(room.contains_rect(clip), "clip {clip:?} out of {room:?}");
    }

    #[test]
    fn gradient_mesh_has_two_vertices_per_stop() {
        let ctx = egui::Context::default();
        let p = Palette::family(egui::Theme::Dark);
        frame(&ctx, vec![], |ui| {
            let mesh = gradient_mesh(
                Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(90.0, 30.0)),
                &p.gradient,
            );
            assert_eq!(mesh.vertices.len(), 6);
            assert_eq!(mesh.indices.len(), 12);
            let _ = ui;
        });
    }

    /// The fills painted with the pointer over `at`, the bar drawn with `p`.
    fn fills_with_pointer_at(p: &Palette, at: impl Fn(Rect) -> egui::Pos2) -> Vec<Color32> {
        let ctx = egui::Context::default();
        let mut bar = Rect::NOTHING;
        frame(&ctx, vec![], |ui| {
            let top = ui.max_rect();
            TitleBar::new(p).show(ui, |_| ());
            bar = Rect::from_min_size(top.min, egui::vec2(top.width(), 36.0));
        });
        let at = at(bar);
        frame(&ctx, vec![crate::test_util::moved(at)], |ui| {
            TitleBar::new(p).show(ui, |_| ());
        });
        let shapes = crate::test_util::shapes(&ctx, vec![crate::test_util::moved(at)], |ui| {
            TitleBar::new(p).show(ui, |_| ());
        });
        crate::test_util::rect_fills(&shapes)
    }

    #[test]
    fn window_buttons_light_up_in_the_palettes_colors() {
        if cfg!(target_os = "macos") {
            return;
        }
        let mut p = Palette::family(egui::Theme::Dark);
        p.close_hover = Color32::from_rgb(1, 2, 3);
        p.chrome_text = Color32::from_rgb(0, 200, 0);
        let close = fills_with_pointer_at(&p, |bar| bar.right_center() - egui::vec2(23.0, 0.0));
        assert!(close.contains(&p.close_hover), "{close:?}");
        let minimize =
            fills_with_pointer_at(&p, |bar| bar.right_center() - egui::vec2(46.0 * 2.5, 0.0));
        assert!(minimize.contains(&chrome_hover(&p)), "{minimize:?}");
        assert_eq!(chrome_hover(&p).r(), 0);
    }

    #[test]
    fn the_familys_close_button_keeps_its_red() {
        use crate::color::rgb;
        for theme in [egui::Theme::Dark, egui::Theme::Light] {
            assert_eq!(Palette::family(theme).close_hover, rgb(0xc42b1c));
        }
    }

    #[test]
    fn gradient_meshes_are_valid_whatever_the_stops() {
        let rect = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(90.0, 30.0));
        let stops = [Color32::RED, Color32::GREEN, Color32::BLUE];
        for n in 0..=3 {
            let mesh = gradient_mesh(rect, &stops[..n]);
            assert!(mesh.is_valid(), "{n} stops");
            if n > 0 {
                assert_eq!(mesh.calc_bounds(), rect, "{n} stops");
            }
        }
        // One stop: the rect filled with it.
        let one = gradient_mesh(rect, &stops[..1]);
        assert!(one.vertices.iter().all(|v| v.color == Color32::RED));
        assert_eq!(one.indices.len(), 6);
        assert!(gradient_mesh(rect, &[]).is_empty());
    }

    #[test]
    fn labels_default_to_english() {
        let l = WindowLabels::default();
        assert_eq!(
            (l.close, l.maximize, l.restore, l.minimize),
            ("Close", "Maximize", "Restore", "Minimize")
        );
    }
}
