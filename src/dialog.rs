//! Modal dialogs: one look for every question an app asks (the look of
//! browsingUnicorns' windows). The window, on the panel's color with round
//! corners and a soft shadow, is centred over a dimmed backdrop that keeps
//! clicks and keys from the app behind; Escape or a click on the backdrop
//! dismisses it. Its title is big, an icon in the accent on its left and a
//! faded subtitle under it if given; its buttons are on the right.

use egui::{Color32, Id, Response, RichText};

use crate::Palette;

/// The narrowest a dialog gets, whatever its text: a dialog shown at
/// startup, while the window may still be tiny, would otherwise wrap its
/// text a few words per line.
pub const MIN_WIDTH: f32 = 320.0;

/// The space between the window's edge and its content.
pub const MARGIN: i8 = 20;

/// A modal dialog: a title over what `show`'s closure draws.
#[derive(Debug)]
pub struct Dialog<'a> {
    id: Id,
    title: &'a str,
    icon: Option<&'a str>,
    subtitle: Option<&'a str>,
    width: f32,
}

/// What [`Dialog::show`] gives back: what its closure returned, and
/// whether the user dismissed the dialog (Escape, or a click on the
/// backdrop) in this frame.
#[derive(Debug)]
pub struct DialogResponse<R> {
    pub inner: R,
    pub dismissed: bool,
}

impl<'a> Dialog<'a> {
    /// A dialog titled `title`; `id_salt` tells it from the others.
    pub fn new(id_salt: impl std::hash::Hash + std::fmt::Debug, title: &'a str) -> Self {
        Self {
            id: Id::unique(id_salt),
            title,
            icon: None,
            subtitle: None,
            width: 400.0,
        }
    }

    /// A glyph (an `egui_phosphor` icon) left of the title, in the accent.
    pub fn icon(mut self, icon: &'a str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// A line under the title, faded (what the dialog is about: a site, a
    /// file).
    pub fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = Some(subtitle);
        self
    }

    /// The width of its content (at least [`MIN_WIDTH`]).
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(MIN_WIDTH);
        self
    }

    /// Draws the dialog, `body` below its title, in this frame.
    pub fn show<R>(
        self,
        ctx: &egui::Context,
        body: impl FnOnce(&mut egui::Ui) -> R,
    ) -> DialogResponse<R> {
        let p = Palette::of_ctx(ctx, ctx.theme());
        let frame = egui::Frame::NONE
            .fill(p.panel)
            .corner_radius(16)
            .inner_margin(MARGIN)
            .shadow(egui::Shadow {
                offset: [0, 8],
                blur: 32,
                spread: 0,
                color: Color32::from_black_alpha(120),
            });
        let modal = egui::Modal::new(self.id)
            .frame(frame)
            .backdrop_color(Color32::from_black_alpha(150))
            .show(ctx, |ui| {
                ui.set_width(self.width);
                // Buttons big enough for a window that asks.
                ui.spacing_mut().button_padding = egui::vec2(14.0, 7.0);
                ui.spacing_mut().item_spacing.x = 8.0;
                self.header(ui);
                ui.add_space(12.0);
                body(ui)
            });
        DialogResponse {
            dismissed: modal.should_close(),
            inner: modal.inner,
        }
    }
}

impl Dialog<'_> {
    /// The icon, the title and the subtitle.
    fn header(&self, ui: &mut egui::Ui) {
        let p = Palette::of(ui);
        ui.horizontal(|ui| {
            if let Some(icon) = self.icon {
                ui.label(RichText::new(icon).size(28.0).color(p.accent_text));
            }
            ui.vertical(|ui| {
                ui.label(RichText::new(self.title).size(18.0).strong().color(p.text));
                if let Some(subtitle) = self.subtitle {
                    ui.label(RichText::new(subtitle).color(p.text_weak));
                }
            });
        });
    }
}

/// The row of a dialog's buttons, below a little space, on the right: the
/// first one `add` adds is the rightmost (the main one comes first).
pub fn buttons<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.add_space(14.0);
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add)
        .inner
}

/// A dialog asking whether to go ahead: `message`, Cancel and the button
/// `confirm` draws (a [`crate::kit::primary_button`], or a
/// [`crate::kit::danger_button`] for what cannot be undone).
/// `Some(true)` once confirmed, `Some(false)` once cancelled (Cancel,
/// Escape, the backdrop), `None` while open.
///
/// The confirm button has the keyboard's focus unless Tab moved it to
/// Cancel: Enter confirms, and nothing behind the dialog gets the key.
pub fn confirm(
    ctx: &egui::Context,
    id_salt: impl std::hash::Hash + std::fmt::Debug,
    title: &str,
    message: &str,
    confirm: impl FnOnce(&mut egui::Ui) -> Response,
) -> Option<bool> {
    let response = Dialog::new(id_salt, title).show(ctx, |ui| {
        ui.label(RichText::new(message).color(Palette::of(ui).text));
        buttons(ui, |ui| {
            let confirm = confirm(ui);
            let cancel = ui.button("Cancel");
            if !cancel.has_focus() && !confirm.has_focus() {
                confirm.request_focus();
            }
            if cancel.clicked() {
                Some(false)
            } else if confirm.clicked() {
                Some(true)
            } else {
                None
            }
        })
    });
    match response.inner {
        None if response.dismissed => Some(false),
        choice => choice,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::{SCREEN, key, run_ui};
    use egui::{Event, PointerButton, RawInput};

    fn input(events: Vec<Event>) -> RawInput {
        RawInput {
            screen_rect: Some(SCREEN),
            events,
            ..Default::default()
        }
    }

    /// One frame of `ctx` with `events`, `body` drawn; the texts painted
    /// with where they are.
    fn frame<T>(
        ctx: &egui::Context,
        events: Vec<Event>,
        mut body: impl FnMut(&egui::Context) -> T,
    ) -> (T, Vec<(String, egui::Rect)>) {
        let mut out = None;
        let full = run_ui(ctx, input(events), |root| {
            out = Some(body(root.ctx()));
        });
        let mut texts = Vec::new();
        fn walk(s: &egui::Shape, texts: &mut Vec<(String, egui::Rect)>) {
            match s {
                egui::Shape::Text(t) => texts.push((
                    t.galley.text().to_string(),
                    t.galley.rect.translate(t.pos.to_vec2()),
                )),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, texts)),
                _ => {}
            }
        }
        for c in &full.shapes {
            walk(&c.shape, &mut texts);
        }
        (out.expect("the body ran"), texts)
    }

    fn ask(ctx: &egui::Context) -> Option<bool> {
        confirm(ctx, "q", "Delete file", "Delete it?", |ui| {
            crate::kit::danger_button(ui, "Delete", true)
        })
    }

    #[test]
    fn a_dialog_shows_its_title_and_body() {
        let ctx = egui::Context::default();
        // A new window is sized in its first frame, painted from the second.
        frame(&ctx, vec![], ask);
        let (_, texts) = frame(&ctx, vec![], ask);
        let names: Vec<&str> = texts.iter().map(|(t, _)| t.as_str()).collect();
        for t in ["Delete file", "Delete it?", "Cancel", "Delete"] {
            assert!(names.contains(&t), "{t} in {names:?}");
        }
    }

    #[test]
    fn a_click_on_a_button_gives_the_choice() {
        for (label, choice) in [("Delete", true), ("Cancel", false)] {
            let ctx = egui::Context::default();
            frame(&ctx, vec![], ask);
            let (_, texts) = frame(&ctx, vec![], ask);
            let at = texts.iter().find(|(t, _)| t == label).unwrap().1.center();
            frame(&ctx, vec![], ask);
            let press = Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            };
            frame(&ctx, vec![Event::PointerMoved(at), press], ask);
            let release = Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            };
            let (got, _) = frame(&ctx, vec![release], ask);
            assert_eq!(got, Some(choice), "{label}");
        }
    }

    #[test]
    fn enter_confirms_and_escape_cancels() {
        let ctx = egui::Context::default();
        frame(&ctx, vec![], ask);
        frame(&ctx, vec![], ask);
        let (got, _) = frame(&ctx, vec![key(egui::Key::Enter)], ask);
        assert_eq!(got, Some(true));

        let ctx = egui::Context::default();
        frame(&ctx, vec![], ask);
        let (got, _) = frame(&ctx, vec![key(egui::Key::Escape)], ask);
        assert_eq!(got, Some(false));
    }

    #[test]
    fn escape_dismisses_a_dialog_without_choosing_for_it() {
        let ctx = egui::Context::default();
        let show = |ctx: &egui::Context| {
            Dialog::new("d", "Downloading")
                .show(ctx, |ui| ui.label("Please wait"))
                .dismissed
        };
        let (dismissed, _) = frame(&ctx, vec![], show);
        assert!(!dismissed);
        let (dismissed, _) = frame(&ctx, vec![key(egui::Key::Escape)], show);
        assert!(dismissed);
    }

    #[test]
    fn the_main_button_is_on_the_right_of_cancel() {
        let ctx = egui::Context::default();
        frame(&ctx, vec![], ask);
        let (_, texts) = frame(&ctx, vec![], ask);
        let x = |label: &str| texts.iter().find(|(t, _)| t == label).unwrap().1.center().x;
        assert!(x("Delete") > x("Cancel"));
    }

    #[test]
    fn the_icon_and_subtitle_frame_the_title() {
        let ctx = egui::Context::default();
        let show = |ctx: &egui::Context| {
            Dialog::new("h", "Install")
                .icon(egui_phosphor::regular::APP_WINDOW)
                .subtitle("example.com")
                .show(ctx, |ui| ui.label("Body"))
                .dismissed
        };
        frame(&ctx, vec![], show);
        let (_, texts) = frame(&ctx, vec![], show);
        let at = |label: &str| texts.iter().find(|(t, _)| t == label).unwrap().1;
        let (icon, title) = (at(egui_phosphor::regular::APP_WINDOW), at("Install"));
        let (subtitle, body) = (at("example.com"), at("Body"));
        assert!(icon.right() <= title.left(), "{icon:?} {title:?}");
        assert!(title.bottom() <= subtitle.top(), "{title:?} {subtitle:?}");
        assert!(subtitle.bottom() < body.top(), "{subtitle:?} {body:?}");
    }

    #[test]
    fn a_dialog_is_never_narrower_than_its_minimum() {
        let ctx = egui::Context::default();
        let show = |ctx: &egui::Context| {
            Dialog::new("w", "Title")
                .width(10.0)
                .show(ctx, |ui| ui.available_width())
                .inner
        };
        frame(&ctx, vec![], show);
        let (width, _) = frame(&ctx, vec![], show);
        assert!(width >= MIN_WIDTH, "{width}");
    }
}
