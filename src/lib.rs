//! The look shared by the Unicorns apps (browsingUnicorns, sendingUnicorns,
//! Coding Unicorns): the family's colors, egui's style, the system's font,
//! the frameless window, the gradient title bar, the tab strip, the
//! widgets of panels and the dialogs.
//!
//! An app calls [`install`] (or [`install_with_fonts`], to add its own
//! fonts to [`fonts`]) once at startup with its [`Palettes`], then
//! [`install_visuals`] whenever they change, and draws with the components;
//! every color comes from the [`Palette`], whose fields an app may change
//! before installing it.

pub mod color;
pub mod dialog;
pub mod kit;
pub mod palette;
pub mod style;
pub mod system_font;
pub mod tabs;
#[cfg(test)]
mod test_util;
pub mod title_bar;
pub mod window;

pub use dialog::{Dialog, DialogResponse};
pub use palette::{Palette, Palettes};
pub use style::{chrome_style, fonts, install, install_visuals, install_with_fonts, visuals};
pub use tabs::{TabEvent, TabStrip, TabStripOutput, TabView};
pub use title_bar::{TitleBar, WindowLabels};

/// Width of lines and outlines.
pub const HAIRLINE: f32 = 1.0;
