# unicorns-ui

The look shared by the Unicorns apps — browsingUnicorns, sendingUnicorns and
Coding Unicorns: night purple and cyan, a gradient title bar without the
system's frame, the system's UI font, Phosphor icons.

```toml
unicorns-ui = { git = "https://github.com/Ajustor/unicornsUi", tag = "v0.1.0" }
```

```rust
let palettes = unicorns_ui::Palettes::family();
unicorns_ui::install(&ctx, &palettes, egui::ThemePreference::System);
```

An app changes any color of a `Palette` before installing it, or derives a
whole palette from three colors with `Palette::from_seed`.

Versions follow semver; while in 0.x, any visible or API change bumps the
minor version.
