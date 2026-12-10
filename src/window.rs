//! The window without the system's frame (Windows, Linux): resized from its
//! edges by hand. macOS keeps its frame, the content drawn under its title
//! bar.

use egui::{CursorIcon, ResizeDirection, ViewportCommand};

/// The border, in points, where the pointer resizes the window.
pub const BORDER: f32 = 4.0;

/// The bottom corners grab a bit more, to be easy to catch. The top ones
/// stay as thin as the top edge: the window's buttons sit under them.
const CORNER: f32 = 8.0;

/// Whether this window is resized by hand: no system frame, not maximized
/// nor full screen.
pub fn resizable(ctx: &egui::Context) -> bool {
    !cfg!(target_os = "macos")
        && ctx.input(|i| {
            let v = i.viewport();
            v.maximized != Some(true) && v.fullscreen != Some(true)
        })
}

/// What the window is sent to go in (`enter`) or out of full screen.
///
/// A maximized window leaves its maximized state first, and gets it back
/// after: winit keeps the client area of a maximized frameless window to
/// the monitor's work area, full screen included, so the page would stop
/// short of the screen's edges and the system would paint its frame (a
/// caption with the title) in the rest.
pub fn fullscreen_commands(enter: bool, maximized: bool) -> Vec<ViewportCommand> {
    match (enter, maximized) {
        (true, true) => vec![
            ViewportCommand::Maximized(false),
            ViewportCommand::Fullscreen(true),
        ],
        (false, true) => vec![
            ViewportCommand::Fullscreen(false),
            ViewportCommand::Maximized(true),
        ],
        (enter, false) => vec![ViewportCommand::Fullscreen(enter)],
    }
}

/// Over an edge, the resize cursor; pressed there, the system resizes the
/// window. Call it last in the frame.
///
/// The edges are sensed in a layer over the app's, so a press on them is
/// theirs alone: the widgets under them (the window's buttons, a scroll
/// bar at the right) are neither clicked nor dragged.
pub fn resize_edges(ctx: &egui::Context) {
    if !resizable(ctx) {
        return;
    }
    let window = ctx.viewport_rect();
    egui::Area::new(egui::Id::unique("unicorns_ui::resize_edges"))
        .order(egui::Order::Foreground)
        .fixed_pos(window.min)
        .constrain(false)
        .movable(false)
        // Interactable, or egui would hit-test nothing in it, the edges
        // included; its own background only senses the hover, so the rest
        // of the window clicks through it.
        .sense(egui::Sense::hover())
        .show(ctx, |ui| {
            for (direction, rect) in regions(window) {
                let id = ui.scope_id().with(direction as u8);
                let response = ui.interact(rect, id, egui::Sense::click_and_drag());
                if response.hovered() || response.is_pointer_button_down_on() {
                    ctx.set_cursor_icon(cursor(direction));
                }
                if response.is_pointer_button_down_on()
                    && ctx.input(|i| i.pointer.primary_pressed())
                {
                    ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction));
                }
            }
        });
}

/// Where each edge and corner of `window` is grabbed.
fn regions(window: egui::Rect) -> [(ResizeDirection, egui::Rect); 8] {
    use ResizeDirection::*;
    let (l, r, t, b) = (window.left(), window.right(), window.top(), window.bottom());
    let rect = |x0: f32, y0: f32, x1: f32, y1: f32| {
        egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1))
    };
    [
        (NorthWest, rect(l, t, l + CORNER, t + BORDER)),
        (NorthEast, rect(r - CORNER, t, r, t + BORDER)),
        (SouthWest, rect(l, b - CORNER, l + CORNER, b)),
        (SouthEast, rect(r - CORNER, b - CORNER, r, b)),
        (North, rect(l + CORNER, t, r - CORNER, t + BORDER)),
        (South, rect(l + CORNER, b - BORDER, r - CORNER, b)),
        (West, rect(l, t + BORDER, l + BORDER, b - CORNER)),
        (East, rect(r - BORDER, t + BORDER, r, b - CORNER)),
    ]
}

/// The edge or corner of `window` under `pointer`, if any.
#[cfg(test)]
fn edge(window: egui::Rect, pointer: egui::Pos2) -> Option<ResizeDirection> {
    regions(window)
        .into_iter()
        .find(|(_, rect)| rect.contains(pointer))
        .map(|(direction, _)| direction)
}

fn cursor(direction: ResizeDirection) -> CursorIcon {
    match direction {
        ResizeDirection::North => CursorIcon::ResizeNorth,
        ResizeDirection::South => CursorIcon::ResizeSouth,
        ResizeDirection::East => CursorIcon::ResizeEast,
        ResizeDirection::West => CursorIcon::ResizeWest,
        ResizeDirection::NorthEast => CursorIcon::ResizeNorthEast,
        ResizeDirection::NorthWest => CursorIcon::ResizeNorthWest,
        ResizeDirection::SouthEast => CursorIcon::ResizeSouthEast,
        ResizeDirection::SouthWest => CursorIcon::ResizeSouthWest,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edges_and_corners_are_found() {
        let w = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let at = |x, y| edge(w, egui::pos2(x, y));
        assert_eq!(at(400.0, 300.0), None);
        assert_eq!(at(400.0, 1.0), Some(ResizeDirection::North));
        assert_eq!(at(400.0, 598.0), Some(ResizeDirection::South));
        assert_eq!(at(1.0, 300.0), Some(ResizeDirection::West));
        assert_eq!(at(799.0, 300.0), Some(ResizeDirection::East));
        assert_eq!(at(5.0, 595.0), Some(ResizeDirection::SouthWest));
        assert_eq!(at(795.0, 594.0), Some(ResizeDirection::SouthEast));
        assert_eq!(at(795.0, 1.0), Some(ResizeDirection::NorthEast));
        assert_eq!(at(3.0, 1.0), Some(ResizeDirection::NorthWest));
        assert_eq!(at(795.0, 6.0), None, "the top corners stay thin");
        assert_eq!(at(400.0, 6.0), None);
        assert_eq!(at(400.0, 594.0), None, "the bottom corners only grab more");
    }

    use crate::test_util::{SCREEN, button, commands, input, moved};
    use egui::{PointerButton, Pos2, Sense};

    /// What a press then a release at `at` sent to the window (press,
    /// release), and whether `body` saw a click on the release; `body`
    /// draws the window's content, `resize_edges` called after it.
    fn press_and_release(
        at: Pos2,
        maximized: bool,
        mut body: impl FnMut(&mut egui::Ui) -> bool,
    ) -> (Vec<ViewportCommand>, Vec<ViewportCommand>, bool) {
        let ctx = egui::Context::default();
        let with = |events| {
            let mut i = input(events);
            let v = i.viewports.entry(egui::ViewportId::ROOT).or_default();
            v.maximized = Some(maximized);
            i
        };
        let mut clicked = false;
        let mut run = |events| {
            commands(&ctx, with(events), |ui| {
                clicked = body(ui);
                resize_edges(ui.ctx());
            })
        };
        // The first frames lay the window out; the pointer comes in.
        run(vec![]);
        run(vec![moved(at)]);
        let pressed = run(vec![button(at, PointerButton::Primary, true)]);
        let released = run(vec![button(at, PointerButton::Primary, false)]);
        (pressed, released, clicked)
    }

    fn resizes(commands: &[ViewportCommand]) -> bool {
        commands
            .iter()
            .any(|c| matches!(c, ViewportCommand::BeginResize(_)))
    }

    /// The title bar, drawn across the window's top; never clicked.
    fn title_bar(ui: &mut egui::Ui) -> bool {
        let p = crate::Palette::family(egui::Theme::Dark);
        crate::TitleBar::new(&p).show(ui, |_| ());
        false
    }

    #[test]
    fn a_press_on_an_edge_resizes_and_clicks_nothing_under_it() {
        if cfg!(target_os = "macos") {
            return;
        }
        let under = egui::Rect::from_min_size(egui::pos2(300.0, 0.0), egui::vec2(100.0, 40.0));
        let (pressed, released, clicked) = press_and_release(egui::pos2(350.0, 1.0), false, |ui| {
            ui.interact(under, egui::Id::unique("under"), Sense::click())
                .clicked()
        });
        assert!(
            pressed.contains(&ViewportCommand::BeginResize(ResizeDirection::North)),
            "{pressed:?}"
        );
        assert!(!clicked, "the button under the edge was clicked");
        assert!(!resizes(&released), "{released:?}");
    }

    #[test]
    fn the_top_edge_over_the_close_button_resizes_and_does_not_close() {
        if cfg!(target_os = "macos") {
            return;
        }
        let at = egui::pos2(SCREEN.right() - 23.0, 1.0);
        let (pressed, released, _) = press_and_release(at, false, title_bar);
        assert!(resizes(&pressed), "{pressed:?}");
        assert!(!released.contains(&ViewportCommand::Close), "{released:?}");
    }

    #[test]
    fn the_close_button_under_the_top_edge_closes() {
        if cfg!(target_os = "macos") {
            return;
        }
        // Just below the top edge, in the top-right corner's old reach.
        for at in [
            egui::pos2(SCREEN.right() - 23.0, BORDER + 1.0),
            egui::pos2(SCREEN.right() - 6.0, BORDER + 2.0),
        ] {
            let (pressed, released, _) = press_and_release(at, false, title_bar);
            assert!(!resizes(&pressed), "{at:?}: {pressed:?}");
            assert!(
                released.contains(&ViewportCommand::Close),
                "{at:?}: {released:?}"
            );
        }
    }

    #[test]
    fn a_press_inside_the_window_sends_nothing() {
        let (pressed, released, _) = press_and_release(egui::pos2(400.0, 300.0), false, |_| false);
        assert!(pressed.is_empty(), "{pressed:?}");
        assert!(released.is_empty(), "{released:?}");
    }

    #[test]
    fn a_maximized_window_is_not_resized_and_its_edges_click_through() {
        let under = egui::Rect::from_min_size(egui::pos2(300.0, 0.0), egui::vec2(100.0, 40.0));
        let (pressed, _, clicked) = press_and_release(egui::pos2(350.0, 1.0), true, |ui| {
            ui.interact(under, egui::Id::unique("under"), Sense::click())
                .clicked()
        });
        assert!(!resizes(&pressed), "{pressed:?}");
        assert!(clicked);
    }

    #[test]
    fn a_maximized_window_is_restored_around_full_screen() {
        use ViewportCommand::{Fullscreen, Maximized};
        assert_eq!(
            fullscreen_commands(true, true),
            [Maximized(false), Fullscreen(true)]
        );
        assert_eq!(
            fullscreen_commands(false, true),
            [Fullscreen(false), Maximized(true)]
        );
        assert_eq!(fullscreen_commands(true, false), [Fullscreen(true)]);
        assert_eq!(fullscreen_commands(false, false), [Fullscreen(false)]);
    }
}
