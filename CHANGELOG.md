# Changelog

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
