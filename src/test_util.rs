//! Run egui frames without a window, with pointer input.
// Used by the tests of later modules.
#![allow(dead_code)]

use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect};

pub const SCREEN: Rect = Rect::from_min_max(Pos2::ZERO, egui::pos2(800.0, 600.0));

/// One frame of `ctx`, its texture deltas dropped: no renderer takes them,
/// and egui panics on deltas dropped unapplied.
pub fn run_ui(
    ctx: &egui::Context,
    input: RawInput,
    body: impl FnMut(&mut egui::Ui),
) -> egui::FullOutput {
    let mut out = ctx.run_ui(input, body);
    out.textures_delta.clear();
    out
}

/// One frame of `ctx` with `events`, `body` drawn in a central panel.
pub fn frame(ctx: &egui::Context, events: Vec<Event>, mut body: impl FnMut(&mut egui::Ui)) {
    let input = RawInput {
        screen_rect: Some(SCREEN),
        events,
        ..Default::default()
    };
    let _ = run_ui(ctx, input, |root| {
        egui::CentralPanel::default().show(root, |ui| body(ui));
    });
}

pub fn moved(at: Pos2) -> Event {
    Event::PointerMoved(at)
}

pub fn button(at: Pos2, button: PointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos: at,
        button,
        pressed,
        modifiers: Modifiers::default(),
    }
}

/// Press then release `which` at `at` over two frames, `body` drawn in
/// each; returns what the second frame's `body` returned.
pub fn click<T>(
    ctx: &egui::Context,
    at: Pos2,
    which: PointerButton,
    mut body: impl FnMut(&mut egui::Ui) -> T,
) -> T {
    frame(ctx, vec![moved(at), button(at, which, true)], |ui| {
        body(ui);
    });
    let mut out = None;
    frame(ctx, vec![button(at, which, false)], |ui| {
        out = Some(body(ui))
    });
    out.expect("the body ran")
}

/// The shapes painted in one frame of `ctx` with `events`, `body` drawn in
/// a central panel.
pub fn shapes(
    ctx: &egui::Context,
    events: Vec<Event>,
    mut body: impl FnMut(&mut egui::Ui),
) -> Vec<egui::Shape> {
    let input = RawInput {
        screen_rect: Some(SCREEN),
        events,
        ..Default::default()
    };
    run_ui(ctx, input, |root| {
        egui::CentralPanel::default().show(root, |ui| body(ui));
    })
    .shapes
    .into_iter()
    .map(|s| s.shape)
    .collect()
}

/// The fills of the rectangles among `shapes`.
pub fn rect_fills(shapes: &[egui::Shape]) -> Vec<egui::Color32> {
    let mut out = Vec::new();
    for s in shapes {
        match s {
            egui::Shape::Rect(r) => out.push(r.fill),
            egui::Shape::Vec(v) => out.extend(rect_fills(v)),
            _ => {}
        }
    }
    out
}

/// The input of one frame with `events`, on a [`SCREEN`]-sized window.
pub fn input(events: Vec<Event>) -> RawInput {
    RawInput {
        screen_rect: Some(SCREEN),
        events,
        ..Default::default()
    }
}

/// One frame of `ctx` with `input`, `body` drawn edge to edge (a central
/// panel without margins); the commands it sent to the window.
pub fn commands(
    ctx: &egui::Context,
    input: RawInput,
    mut body: impl FnMut(&mut egui::Ui),
) -> Vec<egui::ViewportCommand> {
    let mut out = run_ui(ctx, input, |root| {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(root, |ui| body(ui));
    });
    out.viewport_output
        .remove(&egui::ViewportId::ROOT)
        .map(|v| v.commands)
        .unwrap_or_default()
}

/// A key pressed.
pub fn key(key: egui::Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::default(),
    }
}

/// One frame of `ctx` with `events`, `body` drawn in a central panel; all
/// it put out.
pub fn output(
    ctx: &egui::Context,
    events: Vec<Event>,
    mut body: impl FnMut(&mut egui::Ui),
) -> egui::FullOutput {
    run_ui(ctx, input(events), |root| {
        egui::CentralPanel::default().show(root, |ui| body(ui));
    })
}

/// The strokes' colors of the rectangles among `shapes`.
pub fn rect_strokes(shapes: &[egui::Shape]) -> Vec<egui::Color32> {
    let mut out = Vec::new();
    for s in shapes {
        match s {
            egui::Shape::Rect(r) => out.push(r.stroke.color),
            egui::Shape::Vec(v) => out.extend(rect_strokes(v)),
            _ => {}
        }
    }
    out
}
