# Changelog

## [0.6.1] - 2026-12-17

### Changed

- Published on crates.io: `unicorns-ui = "0.6"` instead of the git
  dependency, so that the apps published there (storingUnicorns) can use
  it.

## [0.6.0] - 2026-12-10

### Added

- `Dialog::banner`: the header (icon, title, subtitle) in a band of the
  gradient's purple across the window's top, its other colors glowing in
  it (browsingUnicorns' update window). `dialog::BANNER_HEIGHT`.
- The gallery's Dialogs page: dialogs with a title, an icon, a subtitle or
  a banner (an update, a restart, pairing, deleting, done, failed).

## [0.5.1] - 2026-12-10

### Added

- The gallery in a web page: `web/build.sh` builds it to WebAssembly, the
  `Gallery` workflow publishes it on GitHub Pages.
- An icon (`assets/icon.png`, `assets/icon.ico`): the family's unicorn
  holding a window of components.

### Fixed

- `list_row`: a click on a row's text clicks the row (its text is no
  longer selectable, which took the click).
- The crate builds for the web (`wasm32`): no system's font to look for
  there, egui's own is used.

## [0.5.0] - 2026-12-10

### Added

- A gallery of the components, a page each, in the apps' window:
  `cargo run --example gallery`.

### Changed

- `Dialog` has browsingUnicorns' look: the panel's color, 16pt corners,
  a 20pt margin (`dialog::MARGIN`) and a soft shadow over a darker
  backdrop; an 18pt bold title, with `Dialog::icon` (in the accent, on
  its left) and `Dialog::subtitle` (faded, under it); bigger buttons. A
  dialog is 400pt wide by default (was 360).
- `dialog::buttons` lays them out on the right, the first one added the
  rightmost: `confirm`'s button is right of Cancel.

## [0.4.0] - 2026-12-10

### Added

- `dialog`: one modal dialog for every question an app asks. `Dialog`
  draws a title over any content, centred over a dimmed backdrop that
  keeps clicks and keys from the app; Escape or a click on the backdrop
  dismisses it (`DialogResponse::dismissed`), and it is never narrower
  than `dialog::MIN_WIDTH`. `dialog::confirm` asks whether to go ahead
  (Cancel and a confirm button, focused so Enter confirms);
  `dialog::buttons` lays out a dialog's buttons.

## [0.3.0] - 2026-12-10

### Changed

- egui 0.38 (was 0.31) and egui-phosphor 0.15: the apps move to egui 0.38
  with the kit. The crate needs Rust 1.95.
- Weak text keeps its look: the text faded toward the panel, opaque
  (egui 0.38 would make it translucent).

## [0.2.2] - 2026-12-08

### Changed

- `TabStrip` tabs are easier to tell apart: an inactive tab has a light
  fill (the palette's `control`, `control_hover` under the pointer; a
  faint tint of the chrome's text on the gradient), and the active tab a
  2pt bar along its top in the accent, at least 3:1 on its fill.

## [0.2.1] - 2026-12-04

### Fixed

- `resize_edges` takes the press away from what is under the window's
  edges: they are sensed in a layer over the app's, so a press there no
  longer clicks the window's buttons or drags a scroll bar at the same
  time (a click on Close could resize the window instead). The top
  corners are as thin as the top edge (4pt), so they no longer cover the
  Close button; the bottom corners grab 8pt (12pt before). A maximized or
  full-screen window still has no edges.
- `switch_row` is one Tab stop (its text no longer takes the focus),
  toggled by Space or Enter, shows the focus with a ring on its switch,
  and is a checkbox with its state to screen readers.
- `primary_button`, `danger_button` and segments show the focus with a
  ring in the palette's cyan (dialogs focus their confirm button).
- `segmented` segments are as wide as the widest label needs: when they
  don't all fit side by side, they wrap onto several rows; a label wider
  than the whole bar is cut with an ellipsis, on one line.

## [0.2.0] - 2026-12-04

### Added

- `install_with_fonts`: the look with the app's own fonts (`fonts()` with
  its additions).
- `TabView::icon_color`: a tab's icon in its own color.
- `Palette::close_hover`: the close button's red (the family's `#c42b1c`).
- `kit::pill`: a small rounded label on a palette fill.

### Changed

- Breaking: `TabView` and `Palette` have new fields.
- `install` is for startup only; `install_visuals` never touches the fonts
  (and resets the spacing, as documented).
- Every color comes from the palette: the chrome's style takes the given
  palette (not the family's), visuals set the error, warning and code
  colors, the weak text fill and the widgets' strokes; no white or
  see-through literal is left in the widgets.
- A seeded palette derives its cyan from the accent, and its weak text is
  readable on panels.

### Fixed

- Shrinking tabs no longer overflow their width (the cross's room is kept);
  a long name keeps a tab within `max_width`.
- `gradient_mesh` is valid with fewer than two stops.
- `segmented` and `icon_tabs` accept an empty slice.
- The title bar's content is clipped to its room.

## [0.1.0] - 2026-12-04

### Added

- Palette (family colors, dark and light; derived from three seed colors),
  egui style, system font, frameless window, gradient title bar, tab strip
  and widget kit, taken from browsingUnicorns and sendingUnicorns.
