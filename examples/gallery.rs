//! Every component of the kit, a page each: `cargo run --example gallery`.
//!
//! The window is the apps': no system frame, the gradient title bar (its
//! tabs are the gallery's pages), resized by its edges. Built for the web
//! (`web/build.sh`), it runs in a page's canvas, the bar without window
//! buttons.

use egui::{Color32, RichText, ThemePreference};
use egui_phosphor::regular as icon;
use unicorns_ui::dialog::{self, Dialog};
use unicorns_ui::kit;
use unicorns_ui::title_bar::TitleBar;
use unicorns_ui::{Palette, Palettes, TabEvent, TabStrip, TabView};

/// The gallery, its look installed.
fn gallery(cc: &eframe::CreationContext<'_>) -> Box<dyn eframe::App> {
    unicorns_ui::install(&cc.egui_ctx, &Palettes::family(), ThemePreference::Dark);
    Box::new(Gallery::default())
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("assets/icon.png is a valid PNG");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("unicorns-ui gallery")
            .with_icon(icon)
            .with_inner_size([1040.0, 720.0])
            .with_min_inner_size([640.0, 420.0])
            .with_decorations(false)
            .with_transparent(false),
        ..Default::default()
    };
    eframe::run_native(
        "unicorns-ui gallery",
        options,
        Box::new(|cc| Ok(gallery(cc))),
    )
}

/// On the web: the gallery in the page's `#gallery` canvas.
#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast as _;
    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .and_then(|w| w.document())
            .expect("a document");
        let canvas = document
            .get_element_by_id("gallery")
            .expect("a #gallery canvas")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("#gallery is a canvas");
        let started = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(gallery(cc))),
            )
            .await;
        // The page's loading text gives way to the gallery, or to the error.
        if let Some(loading) = document.get_element_by_id("loading") {
            match started {
                Ok(()) => loading.remove(),
                Err(e) => loading.set_text_content(Some(&format!("The gallery failed: {e:?}"))),
            }
        }
    });
}

/// The gallery's pages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Page {
    Palette,
    Buttons,
    Inputs,
    Cards,
    Tabs,
    Dialogs,
}

impl Page {
    const ALL: [Page; 6] = [
        Page::Palette,
        Page::Buttons,
        Page::Inputs,
        Page::Cards,
        Page::Tabs,
        Page::Dialogs,
    ];

    fn name(self) -> &'static str {
        match self {
            Page::Palette => "Palette",
            Page::Buttons => "Buttons",
            Page::Inputs => "Inputs",
            Page::Cards => "Cards & lists",
            Page::Tabs => "Tabs",
            Page::Dialogs => "Dialogs",
        }
    }

    fn glyph(self) -> &'static str {
        match self {
            Page::Palette => icon::PALETTE,
            Page::Buttons => icon::CURSOR_CLICK,
            Page::Inputs => icon::TEXTBOX,
            Page::Cards => icon::CARDS,
            Page::Tabs => icon::TABS,
            Page::Dialogs => icon::CHAT_CENTERED_TEXT,
        }
    }
}

/// Which dialog of the Dialogs page is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Open {
    Install,
    Delete,
    Confirm,
    Progress,
    // Titles and icons
    UpdateAvailable,
    /// The same, its header in a banner.
    UpdateBanner,
    UpdateReady,
    Pair,
    DeleteProfile,
    Imported,
    Failed,
}

/// A button of a [`message`] dialog: how it looks.
#[derive(Debug, Clone, Copy)]
enum Kind {
    Primary,
    Danger,
    Plain,
    /// Faded, without a frame: a choice set apart (skip this version).
    Faded,
}

/// A tab of the Tabs page's strips.
#[derive(Debug, Clone)]
struct DemoTab {
    key: u64,
    label: String,
    glyph: &'static str,
    color: Option<Color32>,
    modified: bool,
}

#[derive(Debug)]
struct Gallery {
    page: Page,
    theme: usize,
    // Inputs
    name: String,
    search: String,
    wrap: bool,
    sync: bool,
    size: usize,
    view: usize,
    // Tabs
    tabs: Vec<DemoTab>,
    active: u64,
    next_key: u64,
    // Dialogs
    open: Option<Open>,
    app_name: String,
    last_answer: String,
    progress: f32,
}

impl Default for Gallery {
    fn default() -> Self {
        let tab = |key, label: &str, glyph, color, modified| DemoTab {
            key,
            label: label.to_owned(),
            glyph,
            color,
            modified,
        };
        Self {
            page: Page::Palette,
            theme: 0,
            name: "Unicorn".to_owned(),
            search: String::new(),
            wrap: true,
            sync: false,
            size: 1,
            view: 0,
            tabs: vec![
                tab(
                    1,
                    "main.rs",
                    icon::FILE_RS,
                    Some(Color32::from_rgb(222, 165, 132)),
                    false,
                ),
                tab(
                    2,
                    "palette.rs",
                    icon::FILE_RS,
                    Some(Color32::from_rgb(222, 165, 132)),
                    true,
                ),
                tab(3, "README.md", icon::FILE_MD, None, false),
                tab(4, "Cargo.toml", icon::FILE_CODE, None, false),
            ],
            active: 1,
            next_key: 5,
            open: None,
            app_name: "Mail".to_owned(),
            last_answer: "No answer yet".to_owned(),
            progress: 0.0,
        }
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let p = Palette::of(ui);
        egui::Panel::top("title bar")
            .frame(egui::Frame::NONE)
            .exact_size(40.0)
            .show_separator_line(false)
            .show(ui, |ui| self.title_bar(ui, &p));
        egui::Panel::left("pages")
            .frame(egui::Frame::NONE.fill(p.side).inner_margin(10))
            .exact_size(200.0)
            .show_separator_line(false)
            .show(ui, |ui| self.sidebar(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(p.bg).inner_margin(24))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_max_width(720.0);
                        ui.label(RichText::new(self.page.name()).size(24.0).strong());
                        ui.add_space(12.0);
                        match self.page {
                            Page::Palette => palette_page(ui),
                            Page::Buttons => buttons_page(ui),
                            Page::Inputs => self.inputs_page(ui),
                            Page::Cards => cards_page(ui),
                            Page::Tabs => self.tabs_page(ui),
                            Page::Dialogs => self.dialogs_page(ui),
                        }
                    });
            });
        self.dialogs(&ctx);
        // A page has no window edges to drag.
        if !cfg!(target_arch = "wasm32") {
            unicorns_ui::window::resize_edges(&ctx);
        }
    }
}

impl Gallery {
    /// The gradient bar: the pages as tabs on it, the window's buttons (in
    /// a page, the bar alone: the browser has its own).
    fn title_bar(&mut self, ui: &mut egui::Ui, p: &Palette) {
        if cfg!(target_arch = "wasm32") {
            let rect = ui.max_rect();
            unicorns_ui::title_bar::paint_gradient(ui.painter(), rect, &p.gradient);
            let mut bar = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(rect.shrink2(egui::vec2(10.0, 0.0)))
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            unicorns_ui::chrome_style(&mut bar, p);
            self.pages(&mut bar, p);
        } else {
            TitleBar::new(p)
                .height(40.0)
                .show(ui, |ui| self.pages(ui, p));
        }
    }

    /// The gallery's name and the page shown (the Tabs page shows the
    /// strips).
    fn pages(&mut self, ui: &mut egui::Ui, _p: &Palette) {
        ui.label(RichText::new("unicorns-ui").strong());
        ui.label(RichText::new(format!("  {}  {}", self.page.glyph(), self.page.name())).weak());
    }

    /// The pages, one row each; the theme under them.
    fn sidebar(&mut self, ui: &mut egui::Ui) {
        kit::list_heading(ui, "Components");
        for page in Page::ALL {
            let row = kit::list_row(ui, |ui| {
                let p = Palette::of(ui);
                let ink = if page == self.page {
                    p.accent_text
                } else {
                    p.text
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(page.glyph()).size(16.0).color(ink));
                    ui.label(RichText::new(page.name()).color(ink));
                });
            });
            if row.clicked() {
                self.page = page;
            }
        }
        ui.add_space(16.0);
        kit::list_heading(ui, "Theme");
        {
            let themes = [
                (icon::MOON, "Dark"),
                (icon::SUN, "Light"),
                (icon::DESKTOP, "System"),
            ];
            if let Some(chosen) = kit::segmented(ui, &themes, self.theme) {
                self.theme = chosen;
                let theme = [
                    ThemePreference::Dark,
                    ThemePreference::Light,
                    ThemePreference::System,
                ][chosen];
                unicorns_ui::install_visuals(ui.ctx(), &Palettes::family(), theme);
            }
        }
    }

    fn inputs_page(&mut self, ui: &mut egui::Ui) {
        kit::card(
            ui,
            icon::TEXTBOX,
            "Text fields",
            Some("kit::field, kit::search_field"),
            |ui| {
                ui.add(kit::field(&mut self.name, "A name").desired_width(f32::INFINITY));
                kit::search_field(ui, &mut self.search, "Search…");
            },
        );
        kit::card(
            ui,
            icon::TOGGLE_RIGHT,
            "Switches",
            Some("kit::switch_row: one Tab stop, Space or Enter toggles it"),
            |ui| {
                kit::switch_row(
                    ui,
                    "Wrap lines",
                    Some("Long lines go on the next one"),
                    &mut self.wrap,
                );
                kit::switch_row(ui, "Sync this device", None, &mut self.sync);
                ui.horizontal(|ui| {
                    ui.label("A switch alone:");
                    if kit::switch(ui, self.wrap).clicked() {
                        self.wrap = !self.wrap;
                    }
                });
            },
        );
        kit::card(
            ui,
            icon::SQUARES_FOUR,
            "Choices",
            Some("kit::segmented, kit::icon_tabs"),
            |ui| {
                let sizes = [
                    (icon::TEXT_AA, "Small"),
                    (icon::TEXT_AA, "Medium"),
                    (icon::TEXT_AA, "Large"),
                ];
                if let Some(i) = kit::segmented(ui, &sizes, self.size) {
                    self.size = i;
                }
                let views = [
                    (icon::CLOCK_COUNTER_CLOCKWISE, "History", false),
                    (icon::BOOKMARK_SIMPLE, "Bookmarks", false),
                    (icon::DOWNLOAD_SIMPLE, "Downloads", true),
                    (icon::GEAR, "Settings", false),
                ];
                if let Some(i) = kit::icon_tabs(ui, &views, self.view) {
                    self.view = i;
                }
            },
        );
    }

    fn tabs_page(&mut self, ui: &mut egui::Ui) {
        let p = Palette::of(ui);
        ui.label(
            RichText::new(
                "Click to activate, middle-click or the cross to close, drag to move; \
                 a dot marks an unsaved tab.",
            )
            .weak(),
        );
        ui.add_space(8.0);
        let views: Vec<TabView> = self
            .tabs
            .iter()
            .map(|t| TabView {
                key: t.key,
                active: t.key == self.active,
                label: &t.label,
                icon: Some(t.glyph),
                icon_color: t.color,
                modified: t.modified,
                tooltip: Some(&t.label),
            })
            .collect();
        let mut events = Vec::new();
        let mut add = false;
        let trailing = |ui: &mut egui::Ui, add: &mut bool| {
            *add |= kit::icon_button(ui, icon::PLUS, "New tab").clicked();
        };
        kit::list_heading(ui, "In a panel");
        egui::Frame::NONE
            .fill(p.panel)
            .inner_margin(egui::Margin {
                left: 6,
                right: 6,
                top: 6,
                bottom: 0,
            })
            .show(ui, |ui| {
                let strip = TabStrip::new(egui::Id::unique("panel tabs"));
                let out = strip.show(
                    ui,
                    &views,
                    &p,
                    |ui, _| {
                        let _ = ui.button("Close others");
                    },
                    |ui| trailing(ui, &mut add),
                );
                events.extend(out.events);
            });
        ui.add_space(16.0);
        kit::list_heading(ui, "On the title bar, sharing the room");
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 40.0), egui::Sense::hover());
        unicorns_ui::title_bar::paint_gradient(ui.painter(), rect, &p.gradient);
        let mut bar = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink2(egui::vec2(6.0, 0.0)))
                .layout(egui::Layout::left_to_right(egui::Align::Max)),
        );
        unicorns_ui::chrome_style(&mut bar, &p);
        let strip = TabStrip {
            shrink: true,
            on_gradient: true,
            ..TabStrip::new(egui::Id::unique("gradient tabs"))
        };
        let out = strip.show(&mut bar, &views, &p, |_, _| {}, |ui| trailing(ui, &mut add));
        events.extend(out.events);

        for event in events {
            match event {
                TabEvent::Activate(key) => self.active = key,
                TabEvent::Close(key) => {
                    self.tabs.retain(|t| t.key != key);
                    if self.active == key {
                        self.active = self.tabs.first().map_or(0, |t| t.key);
                    }
                }
                TabEvent::Move { from, to } => {
                    let tab = self.tabs.remove(from);
                    self.tabs.insert(to.min(self.tabs.len()), tab);
                }
            }
        }
        if add {
            self.tabs.push(DemoTab {
                key: self.next_key,
                label: format!("untitled-{}.txt", self.next_key),
                glyph: icon::FILE_TEXT,
                color: None,
                modified: true,
            });
            self.active = self.next_key;
            self.next_key += 1;
        }
    }

    fn dialogs_page(&mut self, ui: &mut egui::Ui) {
        kit::card(
            ui,
            icon::APP_WINDOW,
            "Dialog",
            Some("A title, an icon and a subtitle, any content, buttons on the right"),
            |ui| {
                ui.horizontal(|ui| {
                    if kit::primary_button(ui, "Install an app…", true).clicked() {
                        self.open = Some(Open::Install);
                    }
                    if ui.button("Progress…").clicked() {
                        self.open = Some(Open::Progress);
                        self.progress = 0.0;
                    }
                });
            },
        );
        kit::card(
            ui,
            icon::QUESTION,
            "dialog::confirm",
            Some("Enter confirms, Escape or a click beside it cancels"),
            |ui| {
                ui.horizontal(|ui| {
                    if ui.button("Ask to go ahead…").clicked() {
                        self.open = Some(Open::Confirm);
                    }
                    if kit::danger_button(ui, "Delete…", true).clicked() {
                        self.open = Some(Open::Delete);
                    }
                });
                ui.label(RichText::new(&self.last_answer).weak());
            },
        );
        kit::card(
            ui,
            icon::SPARKLE,
            "Titles and icons",
            Some(
                "Dialog::icon, Dialog::subtitle, Dialog::banner: the browser's windows and others",
            ),
            |ui| {
                let examples = [
                    (icon::GIFT, "Update available", Open::UpdateAvailable),
                    (icon::GIFT, "In a banner", Open::UpdateBanner),
                    (icon::ROCKET_LAUNCH, "Ready to restart", Open::UpdateReady),
                    (icon::DEVICES, "Pair a device", Open::Pair),
                    (icon::TRASH, "Delete a profile", Open::DeleteProfile),
                    (icon::CHECK_CIRCLE, "Done", Open::Imported),
                    (icon::WARNING_CIRCLE, "Failed", Open::Failed),
                ];
                ui.horizontal_wrapped(|ui| {
                    for (glyph, name, open) in examples {
                        if ui.button(format!("{glyph}  {name}")).clicked() {
                            self.open = Some(open);
                        }
                    }
                });
            },
        );
    }

    /// A message dialog answered (`Some`): closed, what was chosen shown.
    fn answered(&mut self, choice: Option<String>) {
        if let Some(choice) = choice {
            self.last_answer = choice;
            self.open = None;
        }
    }

    /// The dialog open on the Dialogs page, if any.
    fn dialogs(&mut self, ctx: &egui::Context) {
        let Some(open) = self.open else {
            return;
        };
        match open {
            Open::Install => {
                let mut answer = None;
                let response = Dialog::new("install", "Install this site as an app")
                    .icon(icon::APP_WINDOW)
                    .subtitle("mail.example.com")
                    .show(ctx, |ui| {
                        ui.label(
                            RichText::new(format!("{}  Made to be installed", icon::SEAL_CHECK))
                                .color(kit::cyan_text(ui)),
                        );
                        ui.add_space(6.0);
                        ui.label("Name");
                        ui.add(kit::field(&mut self.app_name, "").desired_width(f32::INFINITY));
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new("It opens in its own window, without tabs.")
                                .small()
                                .weak(),
                        );
                        dialog::buttons(ui, |ui| {
                            let valid = !self.app_name.trim().is_empty();
                            if kit::primary_button(ui, "Install", valid).clicked() {
                                answer = Some(true);
                            }
                            if ui.button("Cancel").clicked() {
                                answer = Some(false);
                            }
                        });
                    });
                if answer.is_some() || response.dismissed {
                    self.last_answer = match answer {
                        Some(true) => format!("Installed {}", self.app_name),
                        _ => "Install cancelled".to_owned(),
                    };
                    self.open = None;
                }
            }
            Open::Confirm | Open::Delete => {
                let choice = if open == Open::Delete {
                    dialog::confirm(
                        ctx,
                        "delete",
                        "Delete this profile?",
                        "Its history, bookmarks and passwords go with it. This can't be undone.",
                        |ui| kit::danger_button(ui, "Delete", true),
                    )
                } else {
                    dialog::confirm(
                        ctx,
                        "confirm",
                        "Restart now?",
                        "The update applies when the app starts again.",
                        |ui| kit::primary_button(ui, "Restart", true),
                    )
                };
                if let Some(choice) = choice {
                    self.last_answer = if choice { "Confirmed" } else { "Cancelled" }.to_owned();
                    self.open = None;
                }
            }
            Open::UpdateAvailable | Open::UpdateBanner => {
                let versions = format!("0.39.1  {}  0.40.0", icon::ARROW_RIGHT);
                let choice = message(
                    ctx,
                    {
                        let dialog = Dialog::new("update", "An update is available")
                            .icon(icon::GIFT)
                            .subtitle(&versions)
                            .width(440.0);
                        if open == Open::UpdateBanner {
                            dialog.banner()
                        } else {
                            dialog
                        }
                    },
                    |ui| {
                        ui.label(RichText::new("In this update").strong());
                        for line in [
                            "Dialogs have the family's look",
                            "A click on a row's title opens it",
                            "Faster start",
                        ] {
                            ui.label(format!("•  {line}"));
                        }
                    },
                    &[
                        (&format!("{}  Update", icon::ARROW_CIRCLE_UP), Kind::Primary),
                        ("Later", Kind::Plain),
                        ("Skip this version", Kind::Faded),
                    ],
                );
                self.answered(choice);
            }
            Open::UpdateReady => {
                let choice = message(
                    ctx,
                    Dialog::new("ready", "Ready to install")
                        .icon(icon::ROCKET_LAUNCH)
                        .subtitle(&format!("0.39.1  {}  0.40.0", icon::ARROW_RIGHT)),
                    |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(icon::CHECK_CIRCLE)
                                    .size(18.0)
                                    .color(kit::ok_text(ui)),
                            );
                            ui.label("Version 0.40.0 is downloaded: it applies once restarted.");
                        });
                    },
                    &[
                        (
                            &format!("{}  Restart now", icon::ARROW_CLOCKWISE),
                            Kind::Primary,
                        ),
                        ("Later", Kind::Plain),
                    ],
                );
                self.answered(choice);
            }
            Open::Pair => {
                let choice = message(
                    ctx,
                    Dialog::new("pair", "Pair a device")
                        .icon(icon::DEVICES)
                        .subtitle("Sync your bookmarks and history"),
                    |ui| {
                        ui.label("On the other device, open Sync and type this code:");
                        ui.add_space(6.0);
                        ui.vertical_centered(|ui| {
                            ui.label(
                                RichText::new("K7Q-4ZP-91M")
                                    .monospace()
                                    .size(26.0)
                                    .color(kit::accent_text(ui)),
                            );
                        });
                        ui.add_space(4.0);
                        ui.label(RichText::new("It expires in 10 minutes.").small().weak());
                    },
                    &[("Done", Kind::Primary), ("Copy the code", Kind::Plain)],
                );
                self.answered(choice);
            }
            Open::DeleteProfile => {
                let choice = message(
                    ctx,
                    Dialog::new("delete profile", "Delete this profile?")
                        .icon(icon::TRASH)
                        .subtitle("Work"),
                    |ui| {
                        ui.label(
                            "Its history, bookmarks, passwords and extensions go with it. \
                             This can't be undone.",
                        );
                    },
                    &[("Delete", Kind::Danger), ("Cancel", Kind::Plain)],
                );
                self.answered(choice);
            }
            Open::Imported => {
                let choice = message(
                    ctx,
                    Dialog::new("imported", "Bookmarks imported")
                        .icon(icon::CHECK_CIRCLE)
                        .subtitle("From Firefox"),
                    |ui| {
                        ui.label("128 bookmarks in 9 folders, and 2 400 pages of history.");
                    },
                    &[("OK", Kind::Primary)],
                );
                self.answered(choice);
            }
            Open::Failed => {
                let choice = message(
                    ctx,
                    Dialog::new("failed", "The download failed")
                        .icon(icon::WARNING_CIRCLE)
                        .subtitle("report-2026.pdf"),
                    |ui| {
                        ui.label(
                            RichText::new("The server closed the connection (error 502).")
                                .color(Palette::of(ui).error),
                        );
                    },
                    &[
                        (
                            &format!("{}  Try again", icon::ARROW_CLOCKWISE),
                            Kind::Primary,
                        ),
                        ("Close", Kind::Plain),
                    ],
                );
                self.answered(choice);
            }
            Open::Progress => {
                self.progress = (self.progress + ctx.input(|i| i.stable_dt) / 4.0).min(1.0);
                ctx.request_repaint();
                let done = self.progress >= 1.0;
                let mut close = false;
                let title = if done {
                    "Downloaded"
                } else {
                    "Downloading the update"
                };
                let glyph = if done {
                    icon::ROCKET_LAUNCH
                } else {
                    icon::DOWNLOAD_SIMPLE
                };
                let response = Dialog::new("progress", title)
                    .icon(glyph)
                    .subtitle("Version 1.2.0")
                    .show(ctx, |ui| {
                        ui.add(egui::ProgressBar::new(self.progress).show_percentage());
                        dialog::buttons(ui, |ui| {
                            close = if done {
                                kit::primary_button(ui, "Restart", true).clicked()
                            } else {
                                ui.button("Hide").clicked()
                            };
                        });
                    });
                if close || response.dismissed {
                    self.open = None;
                }
            }
        }
    }
}

/// `dialog` (its icon, title, subtitle, banner), `body`, then `buttons` on
/// the right (the first one rightmost). Once answered, which
/// button (its text) or "Dismissed" (Escape, a click beside it).
fn message(
    ctx: &egui::Context,
    dialog: Dialog,
    body: impl FnOnce(&mut egui::Ui),
    buttons: &[(&str, Kind)],
) -> Option<String> {
    let response = dialog.show(ctx, |ui| {
        body(ui);
        dialog::buttons(ui, |ui| {
            let mut chosen = None;
            for &(text, kind) in buttons {
                let response = match kind {
                    Kind::Primary => kit::primary_button(ui, text, true),
                    Kind::Danger => kit::danger_button(ui, text, true),
                    Kind::Plain => ui.button(text),
                    Kind::Faded => {
                        ui.add(egui::Button::new(RichText::new(text).weak()).frame(false))
                    }
                };
                if response.clicked() {
                    chosen = Some(text.to_owned());
                }
            }
            chosen
        })
    });
    match response.inner {
        Some(chosen) => Some(chosen),
        None if response.dismissed => Some("Dismissed".to_owned()),
        None => None,
    }
}

/// Every color of the palette shown, its name and hex under it.
fn palette_page(ui: &mut egui::Ui) {
    let p = Palette::of(ui);
    let groups: [(&str, &[(&str, Color32)]); 4] = [
        (
            "Surfaces",
            &[
                ("bg", p.bg),
                ("panel", p.panel),
                ("side", p.side),
                ("hover", p.hover),
                ("border", p.border),
                ("field", p.field),
                ("field_border", p.field_border),
                ("control", p.control),
                ("control_hover", p.control_hover),
            ],
        ),
        (
            "Chrome",
            &[
                ("gradient[0]", p.gradient[0]),
                ("gradient[1]", p.gradient[1]),
                ("gradient[2]", p.gradient[2]),
                ("night", p.night),
                ("night_deep", p.night_deep),
                ("night_hover", p.night_hover),
                ("chrome_text", p.chrome_text),
                ("chrome_text_weak", p.chrome_text_weak),
                ("close_hover", p.close_hover),
            ],
        ),
        (
            "Text and accents",
            &[
                ("text", p.text),
                ("text_weak", p.text_weak),
                ("accent", p.accent),
                ("accent_text", p.accent_text),
                ("cyan", p.cyan),
            ],
        ),
        (
            "Meaning",
            &[
                ("error", p.error),
                ("warning", p.warning),
                ("success", p.success),
            ],
        ),
    ];
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 48.0), egui::Sense::hover());
    unicorns_ui::title_bar::paint_gradient(ui.painter(), rect, &p.gradient);
    ui.painter().text(
        rect.left_center() + egui::vec2(16.0, 0.0),
        egui::Align2::LEFT_CENTER,
        "The title bar's gradient",
        egui::FontId::proportional(15.0),
        p.chrome_text,
    );
    ui.add_space(12.0);
    for (group, colors) in groups {
        kit::list_heading(ui, group);
        // As many swatches a row as the width holds (120 wide, 10 apart).
        let per_row = ((ui.available_width() + 10.0) / 130.0).max(1.0) as usize;
        for row in colors.chunks(per_row) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 10.0;
                for &(name, color) in row {
                    swatch(ui, name, color);
                }
            });
            ui.add_space(10.0);
        }
        ui.add_space(12.0);
    }
}

/// A color, its name and hex, and its contrast with the text on it.
fn swatch(ui: &mut egui::Ui, name: &str, color: Color32) {
    let p = Palette::of(ui);
    ui.vertical(|ui| {
        ui.set_width(120.0);
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(120.0, 56.0), egui::Sense::hover());
        ui.painter().rect_filled(rect, 8, color);
        ui.painter().rect_stroke(
            rect,
            8,
            egui::Stroke::new(unicorns_ui::HAIRLINE, p.border),
            egui::StrokeKind::Inside,
        );
        let ink = unicorns_ui::color::readable_on(p.text, color, 4.5);
        let ratio = unicorns_ui::color::contrast(ink, color);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            format!("Aa  {ratio:.1}:1"),
            egui::FontId::proportional(13.0),
            ink,
        );
        response.on_hover_text("The palette's text made readable on it, and its contrast");
        ui.label(RichText::new(name).strong().size(12.5));
        ui.label(
            RichText::new(format!(
                "#{:02x}{:02x}{:02x}",
                color.r(),
                color.g(),
                color.b()
            ))
            .weak()
            .monospace()
            .size(11.5),
        );
    });
}

fn buttons_page(ui: &mut egui::Ui) {
    kit::card(
        ui,
        icon::CURSOR_CLICK,
        "Buttons",
        Some("Tab moves the focus: a ring shows it"),
        |ui| {
            ui.horizontal(|ui| {
                let _ = kit::primary_button(ui, "Primary", true);
                let _ = kit::primary_button(ui, "Disabled", false);
                let _ = ui.button("Default");
                let _ = kit::danger_button(ui, "Delete", true);
            });
        },
    );
    kit::card(
        ui,
        icon::DOTS_THREE,
        "Icon buttons",
        Some("kit::icon_button: a glyph, named in its tooltip"),
        |ui| {
            ui.horizontal(|ui| {
                for (glyph, tip) in [
                    (icon::ARROW_LEFT, "Back"),
                    (icon::ARROW_RIGHT, "Forward"),
                    (icon::ARROW_CLOCKWISE, "Reload"),
                    (icon::STAR, "Bookmark"),
                    (icon::GEAR, "Settings"),
                ] {
                    let _ = kit::icon_button(ui, RichText::new(glyph).size(18.0), tip);
                }
            });
        },
    );
    kit::card(
        ui,
        icon::TAG,
        "Labels",
        Some("kit::chip, kit::pill, kit::badge"),
        |ui| {
            let p = Palette::of(ui);
            ui.horizontal(|ui| {
                kit::chip(ui, "Running", p.cyan);
                kit::chip(ui, "Failed", p.error);
                kit::chip(ui, "Paused", p.warning);
                kit::chip(ui, "Done", p.success);
            });
            ui.horizontal(|ui| {
                kit::pill(ui, "3", p.accent);
                kit::pill(ui, "New", p.success);
                kit::pill(ui, "Private", p.gradient[0]);
                kit::pill(ui, "Beta", p.warning);
            });
            ui.horizontal(|ui| {
                for (glyph, fill) in [
                    (icon::SHIELD_CHECK, p.gradient[0]),
                    (icon::LIGHTNING, p.gradient[1]),
                    (icon::SPARKLE, p.gradient[2]),
                ] {
                    kit::badge(ui, glyph, 32.0, fill);
                }
            });
        },
    );
}

fn cards_page(ui: &mut egui::Ui) {
    kit::card(
        ui,
        icon::SHIELD_CHECK,
        "A card",
        Some("kit::card: its icon in a badge, a title, a hint, then its controls"),
        |ui| {
            ui.label("Cards group the settings of a panel.");
            ui.horizontal(|ui| {
                let _ = ui.button("A control");
                let _ = ui.button("Another");
            });
        },
    );
    kit::card_frame(ui, |ui| {
        ui.label(RichText::new("kit::card_frame: the card alone").strong());
        ui.label("Its content is free.");
    });
    kit::list_heading(ui, "Today");
    for (glyph, title, address) in [
        (
            icon::GLOBE,
            "The Rust Programming Language",
            "doc.rust-lang.org",
        ),
        (
            icon::GITHUB_LOGO,
            "emilk/egui: an easy-to-use GUI",
            "github.com",
        ),
        (
            icon::NEWSPAPER,
            "This week in Rust",
            "this-week-in-rust.org",
        ),
    ] {
        kit::list_row(ui, |ui| {
            ui.label(RichText::new(glyph).size(16.0));
            ui.vertical(|ui| {
                ui.label(title);
                ui.label(RichText::new(address).weak().small());
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let _ = kit::icon_button(ui, icon::X, "Remove");
            });
        });
    }
    ui.add_space(12.0);
    kit::card_frame(ui, |ui| {
        kit::empty_state(ui, icon::TRAY, "kit::empty_state: nothing here yet");
    });
}
