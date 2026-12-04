//! Run egui frames without a window, with pointer input.
// Used by the tests of later modules.
#![allow(dead_code)]

use egui::{Event, Modifiers, PointerButton, Pos2, RawInput, Rect};

pub const SCREEN: Rect = Rect::from_min_max(Pos2::ZERO, egui::pos2(800.0, 600.0));

/// One frame of `ctx` with `events`, `body` drawn in a central panel.
pub fn frame(ctx: &egui::Context, events: Vec<Event>, mut body: impl FnMut(&mut egui::Ui)) {
    let input = RawInput {
        screen_rect: Some(SCREEN),
        events,
        ..Default::default()
    };
    let _ = ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| body(ui));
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
    ctx.run(input, |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| body(ui));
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
