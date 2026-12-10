//! A row of tabs, on the title bar's gradient or in a panel: the app gives
//! what each tab shows and gets what was done to them.

use egui::{Color32, CornerRadius, Id, Rect, RichText, ScrollArea, Sense};
use egui_phosphor::regular as icon;

use crate::palette::Palette;

/// What a tab shows.
#[derive(Debug, Clone, Copy)]
pub struct TabView<'a> {
    /// The app's key for the tab, given back in [`TabEvent`]s.
    pub key: u64,
    pub active: bool,
    pub label: &'a str,
    /// A Phosphor glyph (or any text) before the label.
    pub icon: Option<&'a str>,
    /// The icon's color (a file type's); `None`: the tab's text color.
    pub icon_color: Option<Color32>,
    /// Unsaved: a dot in place of the cross, until the pointer is over it.
    pub modified: bool,
    pub tooltip: Option<&'a str>,
}

/// What was done to the tabs this frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabEvent {
    Activate(u64),
    Close(u64),
    /// Dragged from index `from` to index `to` (indexes in the slice given).
    Move {
        from: usize,
        to: usize,
    },
}

#[derive(Debug, Clone, Default)]
pub struct TabStripOutput {
    pub events: Vec<TabEvent>,
    /// Where each tab is, in the order given.
    pub tab_rects: Vec<Rect>,
}

/// A row of tabs.
#[derive(Debug, Clone, Copy)]
pub struct TabStrip {
    pub id: Id,
    /// Tabs share the room down to `min_width` before scrolling (browsing);
    /// otherwise each keeps its natural width up to `max_width` (Coding).
    pub shrink: bool,
    /// On the title bar's gradient (else in a panel, the active tab on `bg`).
    pub on_gradient: bool,
    pub min_width: f32,
    pub max_width: f32,
}

const TAB_CORNERS: CornerRadius = CornerRadius {
    nw: 10,
    ne: 10,
    sw: 0,
    se: 0,
};
const SPACING: f32 = 3.0;
/// Room kept right of the tabs for `trailing`.
const TRAILING: f32 = 36.0;

impl TabStrip {
    pub fn new(id: Id) -> Self {
        Self {
            id,
            shrink: false,
            on_gradient: false,
            min_width: 40.0,
            max_width: 210.0,
        }
    }

    /// Draw `tabs`; `context_menu(ui, key)` fills a tab's right-click menu,
    /// `trailing` draws after the last tab (a + button, a split button).
    pub fn show(
        &self,
        ui: &mut egui::Ui,
        tabs: &[TabView],
        p: &Palette,
        mut context_menu: impl FnMut(&mut egui::Ui, u64),
        trailing: impl FnOnce(&mut egui::Ui),
    ) -> TabStripOutput {
        let mut out = TabStripOutput::default();
        let (active_fill, rest, text, weak, hover) = if self.on_gradient {
            (
                p.night,
                gradient_rest(p),
                p.chrome_text,
                p.chrome_text_weak,
                gradient_hover(p),
            )
        } else {
            (p.bg, p.control, p.text, p.text_weak, p.control_hover)
        };
        let bar = active_bar(p, self);
        let room = (ui.available_width() - TRAILING).max(0.0);
        let width = self
            .shrink
            .then(|| shrunk_width(room, tabs.len(), self.min_width, self.max_width));
        let newly_active = newly_active(ui, self.id, tabs);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = SPACING;
            ui.style_mut().always_scroll_the_only_direction = true;
            ScrollArea::horizontal()
                .id_salt(self.id)
                .auto_shrink([true, true])
                .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                .max_width(room)
                .scroll_source(egui::scroll_area::ScrollSource {
                    drag: egui::scroll_area::DragScroll::Never,
                    ..Default::default()
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let mut dragged = None;
                        for (i, tab) in tabs.iter().enumerate() {
                            let ink = if tab.active { text } else { weak };
                            // An inactive tab's fill (lit under the pointer)
                            // goes under its text, in a slot reserved before
                            // the tab is drawn.
                            let under = ui.painter().add(egui::Shape::Noop);
                            let response =
                                self.tab(ui, tab, ink, active_fill, width, &mut out.events);
                            if tab.active {
                                let r = response.rect;
                                ui.painter().rect_filled(
                                    Rect::from_min_max(
                                        egui::pos2(r.left() + BAR_INSET, r.top()),
                                        egui::pos2(r.right() - BAR_INSET, r.top() + BAR_HEIGHT),
                                    ),
                                    1.0,
                                    bar,
                                );
                            } else {
                                let fill = if response.contains_pointer() {
                                    hover
                                } else {
                                    rest
                                };
                                ui.painter().set(
                                    under,
                                    egui::epaint::RectShape::filled(
                                        response.rect,
                                        TAB_CORNERS,
                                        fill,
                                    ),
                                );
                            }
                            if response.clicked() {
                                out.events.push(TabEvent::Activate(tab.key));
                            }
                            if response.middle_clicked() {
                                out.events.push(TabEvent::Close(tab.key));
                            }
                            response.context_menu(|ui| context_menu(ui, tab.key));
                            let response = match tab.tooltip {
                                Some(tip) => response.on_hover_text(tip),
                                None => response,
                            };
                            if tab.active && newly_active {
                                response.scroll_to_me(None);
                            }
                            if response.dragged() || response.drag_stopped() {
                                dragged = Some((i, response.drag_stopped()));
                            }
                            out.tab_rects.push(response.rect);
                        }
                        if let Some((from, dropped)) = dragged {
                            self.drag(ui, &out.tab_rects, from, dropped, p, &mut out.events);
                        }
                    });
                });
            trailing(ui);
        });
        out
    }

    /// One tab: icon, label, the cross (or the unsaved dot).
    fn tab(
        &self,
        ui: &mut egui::Ui,
        tab: &TabView,
        ink: Color32,
        active_fill: Color32,
        width: Option<f32>,
        events: &mut Vec<TabEvent>,
    ) -> egui::Response {
        ui.scope_builder(
            egui::UiBuilder::new()
                .id_salt((self.id, tab.key))
                .sense(Sense::click_and_drag()),
            |ui| {
                // Over the whole tab, padding included: the tab's own
                // response, on its rect of the last frame.
                let hovered = ui.response().contains_pointer();
                let fill = if tab.active {
                    active_fill
                } else {
                    Color32::TRANSPARENT
                };
                egui::Frame::NONE
                    .fill(fill)
                    .corner_radius(TAB_CORNERS)
                    .inner_margin(egui::Margin {
                        left: 12,
                        right: 8,
                        top: 7,
                        bottom: 7,
                    })
                    .show(ui, |ui| {
                        match width {
                            Some(w) => ui.set_width(w - 20.0),
                            None => ui.set_max_width(self.max_width - 20.0),
                        }
                        ui.horizontal(|ui| {
                            if let Some(glyph) = tab.icon {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(glyph).color(tab.icon_color.unwrap_or(ink)),
                                    )
                                    .selectable(false),
                                );
                            }
                            // The cross's room is kept before the label
                            // takes the rest, the same for the dot.
                            let cross = cross_width(ui);
                            let label_room =
                                (ui.available_width() - cross - ui.spacing().item_spacing.x)
                                    .max(0.0);
                            ui.scope(|ui| {
                                ui.set_max_width(label_room);
                                ui.add(
                                    egui::Label::new(RichText::new(tab.label).color(ink))
                                        .selectable(false)
                                        .truncate(),
                                );
                            });
                            let glyph = if tab.modified && !hovered {
                                UNSAVED
                            } else {
                                icon::X
                            };
                            let close = ui.add(
                                egui::Button::new(
                                    RichText::new(glyph).color(ink.gamma_multiply(0.7)).small(),
                                )
                                .frame(false)
                                .min_size(egui::vec2(cross, 0.0)),
                            );
                            if close.clicked() {
                                events.push(TabEvent::Close(tab.key));
                            }
                        });
                    });
            },
        )
        .response
    }

    /// A tab being dragged: a bar where it would land; dropped, it moves.
    fn drag(
        &self,
        ui: &egui::Ui,
        rects: &[Rect],
        from: usize,
        dropped: bool,
        p: &Palette,
        events: &mut Vec<TabEvent>,
    ) {
        let Some(pointer) = ui.ctx().pointer_latest_pos() else {
            return;
        };
        let (slot, to) = drop_slot(rects, from, pointer.x);
        if to == from {
            return;
        }
        if dropped {
            events.push(TabEvent::Move { from, to });
            return;
        }
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        let x = rects
            .get(slot)
            .map_or(rects[rects.len() - 1].right() + 1.5, |r| r.left() - 1.5);
        ui.painter()
            .vline(x, rects[from].y_range(), egui::Stroke::new(3.0_f32, p.cyan));
    }
}

/// The unsaved tab's dot, in place of the cross.
const UNSAVED: &str = "●";

/// The width of a tab's cross (or its unsaved dot, the wider of the two).
fn cross_width(ui: &egui::Ui) -> f32 {
    let width = |glyph: &str| {
        egui::WidgetText::from(RichText::new(glyph).small())
            .into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                egui::TextStyle::Button,
            )
            .size()
            .x
    };
    width(icon::X).max(width(UNSAVED))
}

/// An inactive tab under the pointer on the gradient: a see-through tint
/// of the chrome's text.
fn gradient_hover(p: &Palette) -> Color32 {
    p.chrome_text.gamma_multiply(28.0 / 255.0)
}

/// An inactive tab at rest on the gradient: a fainter tint, so that each
/// tab shows where it starts and ends.
fn gradient_rest(p: &Palette) -> Color32 {
    p.chrome_text.gamma_multiply(14.0 / 255.0)
}

/// The active tab's bar along its top: the accent, made to stand out (3:1)
/// on the tab's fill.
fn active_bar(p: &Palette, strip: &TabStrip) -> Color32 {
    let fill = if strip.on_gradient { p.night } else { p.bg };
    crate::color::readable_on(p.accent, fill, 3.0)
}

/// The active tab's bar: its height, and how far it stays from the tab's
/// rounded corners.
const BAR_HEIGHT: f32 = 2.0;
const BAR_INSET: f32 = 8.0;

/// Where a tab dragged from index `from` goes when the pointer is at `x`:
/// the gap it is over (after the tabs whose middle is left of `x`), and its
/// index once moved there.
fn drop_slot(rects: &[Rect], from: usize, x: f32) -> (usize, usize) {
    let slot = rects.iter().filter(|r| r.center().x < x).count();
    let to = if slot > from { slot - 1 } else { slot };
    (slot, to)
}

/// Each tab's width when `tabs` of them share `room`, within bounds.
fn shrunk_width(room: f32, tabs: usize, min: f32, max: f32) -> f32 {
    if tabs == 0 {
        return max;
    }
    (room / tabs as f32 - SPACING).clamp(min, max)
}

/// Whether the active tab changed since the last frame (it is then scrolled
/// into view, once: the user may scroll away from it).
fn newly_active(ui: &egui::Ui, id: Id, tabs: &[TabView]) -> bool {
    let active = tabs.iter().find(|t| t.active).map(|t| t.key);
    let shown = id.with("active tab");
    ui.data_mut(|d| {
        let changed = d.get_temp::<Option<u64>>(shown) != Some(active);
        d.insert_temp(shown, active);
        changed
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::{click, frame};
    use egui::PointerButton;

    fn views(n: usize) -> Vec<(u64, String)> {
        (0..n as u64).map(|k| (k, format!("file_{k}.rs"))).collect()
    }

    fn run(
        ui: &mut egui::Ui,
        strip: &TabStrip,
        tabs: &[(u64, String)],
        active: u64,
    ) -> TabStripOutput {
        let p = Palette::family(egui::Theme::Dark);
        let views: Vec<TabView> = tabs
            .iter()
            .map(|(k, label)| TabView {
                key: *k,
                active: *k == active,
                label,
                icon: None,
                icon_color: None,
                modified: *k == 1,
                tooltip: None,
            })
            .collect();
        strip.show(ui, &views, &p, |_, _| {}, |_| {})
    }

    #[test]
    fn drop_slot_finds_the_gap_and_the_new_index() {
        let rects: Vec<Rect> = (0..4)
            .map(|i| {
                Rect::from_min_size(egui::pos2(i as f32 * 100.0, 0.0), egui::vec2(100.0, 30.0))
            })
            .collect();
        // Tab 0 dragged right of tab 2's middle: lands after tab 2.
        assert_eq!(drop_slot(&rects, 0, 260.0), (3, 2));
        // Tab 3 dragged to the far left: first.
        assert_eq!(drop_slot(&rects, 3, -10.0), (0, 0));
        // Over itself: no move.
        assert_eq!(drop_slot(&rects, 1, 150.0), (1, 1));
    }

    #[test]
    fn shrunk_width_shares_the_room_within_bounds() {
        assert_eq!(shrunk_width(1000.0, 2, 40.0, 210.0), 210.0);
        let w = shrunk_width(600.0, 10, 40.0, 210.0);
        assert!(w < 210.0 && w > 40.0, "{w}");
        assert_eq!(shrunk_width(100.0, 50, 40.0, 210.0), 40.0);
    }

    #[test]
    fn tabs_that_do_not_shrink_keep_their_width_and_scroll() {
        let ctx = egui::Context::default();
        let strip = TabStrip::new(Id::unique("t"));
        let mut few = TabStripOutput::default();
        frame(&ctx, vec![], |ui| few = run(ui, &strip, &views(3), 0));
        let mut many = TabStripOutput::default();
        frame(&ctx, vec![], |ui| many = run(ui, &strip, &views(30), 0));
        assert_eq!(few.tab_rects[0].width(), many.tab_rects[0].width());
        // 30 tabs don't fit in 800 points: the strip scrolls.
        assert!(many.tab_rects.last().unwrap().right() > 800.0);
    }

    #[test]
    fn shrinking_tabs_get_narrower() {
        let ctx = egui::Context::default();
        let strip = TabStrip {
            shrink: true,
            ..TabStrip::new(Id::unique("s"))
        };
        let mut few = TabStripOutput::default();
        frame(&ctx, vec![], |ui| few = run(ui, &strip, &views(2), 0));
        let mut many = TabStripOutput::default();
        frame(&ctx, vec![], |ui| many = run(ui, &strip, &views(8), 0));
        assert!(many.tab_rects[0].width() < few.tab_rects[0].width());
    }

    #[test]
    fn shrinking_tabs_fit_in_the_room_with_their_cross() {
        let ctx = egui::Context::default();
        let strip = TabStrip {
            shrink: true,
            ..TabStrip::new(Id::unique("f"))
        };
        let tabs = views(12);
        let mut out = TabStripOutput::default();
        let mut left = 0.0;
        let mut width = 0.0;
        for _ in 0..2 {
            frame(&ctx, vec![], |ui| {
                left = ui.max_rect().left();
                width = ui.available_width();
                out = run(ui, &strip, &tabs, 0);
            });
        }
        assert_eq!(width, 784.0);
        let room = left + width - TRAILING;
        let expected = shrunk_width(width - TRAILING, 12, strip.min_width, strip.max_width);
        for (i, r) in out.tab_rects.iter().enumerate() {
            assert!(
                r.right() <= room + 0.5,
                "tab {i} ends at {} > {room}",
                r.right()
            );
            assert!(
                (r.width() - expected).abs() < 0.5,
                "tab {i}: {} wide",
                r.width()
            );
        }
    }

    #[test]
    fn a_long_name_keeps_the_tab_within_its_max_width() {
        let ctx = egui::Context::default();
        let strip = TabStrip::new(Id::unique("l"));
        let tabs = vec![(
            0,
            "a_very_long_file_name_that_goes_on_and_on_and_on.rs".to_owned(),
        )];
        let mut out = TabStripOutput::default();
        frame(&ctx, vec![], |ui| out = run(ui, &strip, &tabs, 0));
        let w = out.tab_rects[0].width();
        assert!(w <= strip.max_width + 0.5, "{w}");
    }

    #[test]
    fn clicks_activate_and_middle_clicks_close() {
        let ctx = egui::Context::default();
        let strip = TabStrip::new(Id::unique("c"));
        let tabs = views(3);
        let mut layout = TabStripOutput::default();
        frame(&ctx, vec![], |ui| layout = run(ui, &strip, &tabs, 0));
        let second = layout.tab_rects[2].center();
        let out = click(&ctx, second, PointerButton::Primary, |ui| {
            run(ui, &strip, &tabs, 0)
        });
        assert!(
            out.events.contains(&TabEvent::Activate(2)),
            "{:?}",
            out.events
        );
        let out = click(&ctx, second, PointerButton::Middle, |ui| {
            run(ui, &strip, &tabs, 0)
        });
        assert!(out.events.contains(&TabEvent::Close(2)), "{:?}", out.events);
    }

    #[test]
    fn a_right_click_opens_the_menu_of_that_tab() {
        let ctx = egui::Context::default();
        let strip = TabStrip::new(Id::unique("menu"));
        let p = Palette::family(egui::Theme::Dark);
        let tabs = views(3);
        let views: Vec<TabView> = tabs
            .iter()
            .map(|(k, label)| TabView {
                key: *k,
                active: *k == 0,
                label,
                icon: None,
                icon_color: None,
                modified: false,
                tooltip: None,
            })
            .collect();
        let mut layout = TabStripOutput::default();
        frame(&ctx, vec![], |ui| {
            layout = strip.show(ui, &views, &p, |_, _| {}, |_| {});
        });
        let mut asked = Vec::new();
        let at = layout.tab_rects[2].center();
        click(&ctx, at, PointerButton::Secondary, |ui| {
            strip.show(ui, &views, &p, |_, key| asked.push(key), |_| {});
        });
        frame(&ctx, vec![], |ui| {
            strip.show(ui, &views, &p, |_, key| asked.push(key), |_| {});
        });
        assert!(!asked.is_empty(), "the menu was not shown");
        assert!(asked.iter().all(|k| *k == 2), "{asked:?}");
    }

    #[test]
    fn the_newly_active_tab_is_scrolled_into_view() {
        let ctx = egui::Context::default();
        let strip = TabStrip::new(Id::unique("scroll"));
        let tabs = views(31);
        let mut left = 0.0;
        let mut out = TabStripOutput::default();
        frame(&ctx, vec![], |ui| {
            left = ui.max_rect().left();
            out = run(ui, &strip, &tabs, 0);
        });
        let room = left + ui_room(&ctx);
        assert!(
            out.tab_rects[30].right() > room,
            "the last tab starts hidden"
        );
        // The scroll is animated (a third of a second at most).
        for _ in 0..30 {
            frame(&ctx, vec![], |ui| out = run(ui, &strip, &tabs, 30));
        }
        let last = out.tab_rects[30];
        assert!(
            last.left() >= left - 0.5 && last.right() <= room + 0.5,
            "{last:?} outside {left}..{room}"
        );
    }

    /// The width the strips of `ctx`'s frames give their tabs.
    fn ui_room(ctx: &egui::Context) -> f32 {
        let mut width = 0.0;
        frame(ctx, vec![], |ui| width = ui.available_width());
        width - TRAILING
    }

    #[test]
    fn the_cross_closes_without_activating() {
        let ctx = egui::Context::default();
        let strip = TabStrip::new(Id::unique("x"));
        let tabs = views(3);
        let mut layout = TabStripOutput::default();
        frame(&ctx, vec![], |ui| layout = run(ui, &strip, &tabs, 0));
        let rect = layout.tab_rects[2];
        // The cross ends at the tab's 8-point right margin: 2 points
        // inside, whatever its font makes its width.
        let cross = egui::pos2(rect.right() - 10.0, rect.center().y);
        let out = click(&ctx, cross, PointerButton::Primary, |ui| {
            run(ui, &strip, &tabs, 0)
        });
        assert_eq!(out.events, vec![TabEvent::Close(2)]);
    }

    /// The shapes of one frame of `strip` over `tabs`, tab 0 active, and
    /// where its tabs are.
    fn painted(strip: &TabStrip, p: &Palette) -> (Vec<egui::Shape>, Vec<Rect>) {
        let ctx = egui::Context::default();
        let tabs: Vec<TabView> = (0..3)
            .map(|k| TabView {
                key: k,
                active: k == 0,
                label: "tab",
                icon: None,
                icon_color: None,
                modified: false,
                tooltip: None,
            })
            .collect();
        let mut out = TabStripOutput::default();
        frame(&ctx, vec![], |ui| {
            out = strip.show(ui, &tabs, p, |_, _| {}, |_| {});
        });
        let shapes = crate::test_util::shapes(&ctx, vec![], |ui| {
            strip.show(ui, &tabs, p, |_, _| {}, |_| {});
        });
        (shapes, out.tab_rects)
    }

    fn filled_rects(shapes: &[egui::Shape]) -> Vec<(Rect, Color32)> {
        shapes
            .iter()
            .filter_map(|s| match s {
                egui::Shape::Rect(r) => Some((r.rect, r.fill)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn inactive_tabs_are_filled_so_each_one_shows() {
        let p = Palette::family(egui::Theme::Dark);
        let (shapes, rects) = painted(&TabStrip::new(Id::unique("f")), &p);
        let fills = filled_rects(&shapes);
        for tab in &rects[1..] {
            assert!(fills.contains(&(*tab, p.control)), "{tab:?} in {fills:?}");
        }
        let strip = TabStrip {
            on_gradient: true,
            ..TabStrip::new(Id::unique("g"))
        };
        let (shapes, rects) = painted(&strip, &p);
        let fills = filled_rects(&shapes);
        assert!(fills.contains(&(rects[1], gradient_rest(&p))), "{fills:?}");
    }

    #[test]
    fn the_active_tab_has_an_accent_bar_on_top() {
        for (on_gradient, p) in [
            (false, Palette::family(egui::Theme::Dark)),
            (false, Palette::family(egui::Theme::Light)),
            (true, Palette::family(egui::Theme::Dark)),
        ] {
            let strip = TabStrip {
                on_gradient,
                ..TabStrip::new(Id::unique("a"))
            };
            let (shapes, rects) = painted(&strip, &p);
            let bar = active_bar(&p, &strip);
            let found = filled_rects(&shapes).into_iter().find(|(r, fill)| {
                *fill == bar && r.top() == rects[0].top() && r.height() == BAR_HEIGHT
            });
            let (r, _) = found.unwrap_or_else(|| panic!("no bar (on_gradient {on_gradient})"));
            assert!(
                r.left() > rects[0].left() && r.right() < rects[0].right(),
                "{r:?}"
            );
            let fill = if on_gradient { p.night } else { p.bg };
            assert!(
                crate::color::contrast(bar, fill) >= 3.0,
                "on_gradient {on_gradient}"
            );
        }
    }

    #[test]
    fn the_hover_fill_is_drawn_under_the_label() {
        let ctx = egui::Context::default();
        let strip = TabStrip::new(Id::unique("h"));
        let tabs = views(3);
        let mut layout = TabStripOutput::default();
        frame(&ctx, vec![], |ui| layout = run(ui, &strip, &tabs, 0));
        let at = layout.tab_rects[2].left_center() + egui::vec2(20.0, 0.0);
        let input = egui::RawInput {
            screen_rect: Some(crate::test_util::SCREEN),
            events: vec![crate::test_util::moved(at)],
            ..Default::default()
        };
        let shapes = crate::test_util::run_ui(&ctx, input, |root| {
            egui::CentralPanel::default().show(root, |ui| {
                run(ui, &strip, &tabs, 0);
            });
        })
        .shapes;
        let hover = Palette::family(egui::Theme::Dark).control_hover;
        let fill = shapes
            .iter()
            .position(|s| matches!(&s.shape, egui::Shape::Rect(r) if r.fill == hover && r.rect == layout.tab_rects[2]))
            .expect("the hovered tab is filled");
        let label = shapes
            .iter()
            .position(
                |s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.text() == "file_2.rs"),
            )
            .expect("the label is drawn");
        assert!(fill < label, "fill at {fill}, label at {label}");
    }

    #[test]
    fn a_hovered_tab_on_the_gradient_is_lit_with_the_chrome_text() {
        let ctx = egui::Context::default();
        let strip = TabStrip {
            on_gradient: true,
            ..TabStrip::new(Id::unique("g"))
        };
        let mut p = Palette::family(egui::Theme::Dark);
        p.chrome_text = Color32::from_rgb(0, 200, 0);
        let tabs: Vec<TabView> = (0..3)
            .map(|k| TabView {
                key: k,
                active: k == 0,
                label: "tab",
                icon: None,
                icon_color: None,
                modified: false,
                tooltip: None,
            })
            .collect();
        let mut out = TabStripOutput::default();
        frame(&ctx, vec![], |ui| {
            out = strip.show(ui, &tabs, &p, |_, _| {}, |_| {});
        });
        let at = out.tab_rects[2].left_center() + egui::vec2(20.0, 0.0);
        frame(&ctx, vec![crate::test_util::moved(at)], |ui| {
            strip.show(ui, &tabs, &p, |_, _| {}, |_| {});
        });
        let shapes = crate::test_util::shapes(&ctx, vec![crate::test_util::moved(at)], |ui| {
            strip.show(ui, &tabs, &p, |_, _| {}, |_| {});
        });
        let fills = crate::test_util::rect_fills(&shapes);
        assert!(fills.contains(&gradient_hover(&p)), "{fills:?}");
        assert_eq!(gradient_hover(&p).r(), 0);
    }

    #[test]
    fn the_icon_takes_its_own_color_or_the_tabs() {
        let ctx = egui::Context::default();
        let strip = TabStrip::new(Id::unique("i"));
        let p = Palette::family(egui::Theme::Dark);
        let tab = |key, glyph, icon_color| TabView {
            key,
            active: true,
            label: "tab",
            icon: Some(glyph),
            icon_color,
            modified: false,
            tooltip: None,
        };
        let tabs = [tab(0, "A", Some(Color32::RED)), tab(1, "B", None)];
        let shapes = crate::test_util::shapes(&ctx, vec![], |ui| {
            strip.show(ui, &tabs, &p, |_, _| {}, |_| {});
        });
        let color_of = |glyph: &str| {
            shapes
                .iter()
                .find_map(|s| match s {
                    egui::Shape::Text(t) if t.galley.text() == glyph => {
                        Some(t.galley.job.sections[0].format.color)
                    }
                    _ => None,
                })
                .unwrap_or_else(|| panic!("{glyph} not painted"))
        };
        assert_eq!(color_of("A"), Color32::RED);
        assert_eq!(color_of("B"), p.text);
    }

    /// The texts painted in one frame of the strip, the pointer at `at`.
    fn texts_with_pointer_at(
        ctx: &egui::Context,
        strip: &TabStrip,
        tabs: &[(u64, String)],
        at: egui::Pos2,
    ) -> Vec<String> {
        let input = egui::RawInput {
            screen_rect: Some(crate::test_util::SCREEN),
            events: vec![crate::test_util::moved(at)],
            ..Default::default()
        };
        crate::test_util::run_ui(ctx, input, |root| {
            egui::CentralPanel::default().show(root, |ui| {
                run(ui, strip, tabs, 0);
            });
        })
        .shapes
        .into_iter()
        .filter_map(|s| match s.shape {
            egui::Shape::Text(t) => Some(t.galley.text().to_owned()),
            _ => None,
        })
        .collect()
    }

    #[test]
    fn an_unsaved_tab_shows_the_dot_until_the_pointer_is_over_it() {
        let ctx = egui::Context::default();
        let strip = TabStrip::new(Id::unique("d"));
        let tabs = views(3);
        let mut layout = TabStripOutput::default();
        frame(&ctx, vec![], |ui| layout = run(ui, &strip, &tabs, 0));
        let away = texts_with_pointer_at(&ctx, &strip, &tabs, egui::pos2(400.0, 500.0));
        assert!(away.iter().any(|t| t == "●"), "{away:?}");
        // On the left padding of the unsaved tab: still over the tab.
        let rect = layout.tab_rects[1];
        let edge = egui::pos2(rect.left() + 4.0, rect.center().y);
        let over = texts_with_pointer_at(&ctx, &strip, &tabs, edge);
        assert!(!over.iter().any(|t| t == "●"), "{over:?}");
        assert_eq!(over.iter().filter(|t| *t == icon::X).count(), 3, "{over:?}");
    }

    /// Press at `from`, move to `to` in steps, release there; every event
    /// of the strip over those frames.
    fn drag_between(
        ctx: &egui::Context,
        strip: &TabStrip,
        tabs: &[(u64, String)],
        from: egui::Pos2,
        to: egui::Pos2,
    ) -> Vec<TabEvent> {
        use crate::test_util::{button, moved};
        let mut events = Vec::new();
        let step = |input: Vec<egui::Event>, events: &mut Vec<TabEvent>| {
            frame(ctx, input, |ui| {
                events.extend(run(ui, strip, tabs, 0).events)
            });
        };
        step(
            vec![moved(from), button(from, PointerButton::Primary, true)],
            &mut events,
        );
        for i in 1..=5 {
            step(vec![moved(from.lerp(to, i as f32 / 5.0))], &mut events);
        }
        step(vec![button(to, PointerButton::Primary, false)], &mut events);
        events
    }

    #[test]
    fn dragging_a_tab_past_another_moves_it() {
        let ctx = egui::Context::default();
        let strip = TabStrip::new(Id::unique("m"));
        let tabs = views(3);
        let mut layout = TabStripOutput::default();
        frame(&ctx, vec![], |ui| layout = run(ui, &strip, &tabs, 0));
        let r = &layout.tab_rects;
        let from = r[0].left_center() + egui::vec2(20.0, 0.0);
        let to = r[2].center() + egui::vec2(10.0, 0.0);
        let events = drag_between(&ctx, &strip, &tabs, from, to);
        assert!(
            events.contains(&TabEvent::Move { from: 0, to: 2 }),
            "{events:?}"
        );
        assert!(!events.contains(&TabEvent::Activate(0)), "{events:?}");
    }

    #[test]
    fn dragging_a_tab_over_its_own_slot_does_not_move_it() {
        let ctx = egui::Context::default();
        let strip = TabStrip::new(Id::unique("n"));
        let tabs = views(3);
        let mut layout = TabStripOutput::default();
        frame(&ctx, vec![], |ui| layout = run(ui, &strip, &tabs, 0));
        let r = &layout.tab_rects;
        let from = r[1].left_center() + egui::vec2(20.0, 0.0);
        // Past its own middle, short of the next tab's.
        let to = r[1].center() + egui::vec2(10.0, 0.0);
        assert!(to.x - from.x > 6.0, "a drag, not a click");
        let events = drag_between(&ctx, &strip, &tabs, from, to);
        assert!(
            !events.iter().any(|e| matches!(e, TabEvent::Move { .. })),
            "{events:?}"
        );
    }
}
