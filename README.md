# unicorns-ui

<img src="assets/icon.png" alt="" width="96" align="right">

The look shared by the Unicorns apps — browsingUnicorns, sendingUnicorns and
Coding Unicorns: night purple and cyan, a gradient title bar without the
system's frame, the system's UI font, Phosphor icons.

```toml
unicorns-ui = { git = "https://github.com/Ajustor/unicorns-ui", tag = "v0.5.0" }
```

Every component, a page each (palette, buttons, inputs, cards and lists,
tabs, dialogs), in the apps' frameless window:

```sh
cargo run --example gallery
```

The same gallery runs in a web page (WebAssembly): `sh web/build.sh` builds
it in `web/dist` (see the script for what it needs), and the `Gallery`
workflow publishes it on GitHub Pages on each push to `main`.

Once at startup (it sets the fonts, reading the system's from disk):

```rust
let palettes = unicorns_ui::Palettes::family();
unicorns_ui::install(&ctx, &palettes, egui::ThemePreference::System);
```

An app with fonts of its own adds them to the kit's and installs both:

```rust
let mut fonts = unicorns_ui::fonts();
// fonts.font_data.insert("mono".into(), …); fonts.families…
unicorns_ui::install_with_fonts(&ctx, &palettes, egui::ThemePreference::System, fonts);
```

When the palettes or the theme change later, `install_visuals` alone (cheap,
fonts untouched). It resets egui's spacing (`item_spacing`, `button_padding`,
`interact_size`, scroll bars): set an app's own spacing after it.

An app changes any color of a `Palette` before installing it, or derives a
whole palette from three colors with `Palette::from_seed`. Every color the
kit draws comes from the palette.

Versions follow semver; while in 0.x, any visible or API change bumps the
minor version.
