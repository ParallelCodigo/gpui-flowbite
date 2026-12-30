//! The surrounding UI is deliberately quiet. Only the previews use semantic tones.
use super::*;
use art::Glyph;
use catalog::GROUPS;
use gpui::{AnyElement, FontWeight as Weight, Role, Stateful};
use gpui_flowbite::{
    Badge, Button, ButtonVariant, CodeBlock, ColorPicker, CommandPalette, ControlSize, Divider,
    Drawer, Icon, Kbd, Modal, SearchInput, Sidebar, Toggle, Tone,
};
use preferences::ACCENTS;

/// Custom navigation uses the same focus treatment for pointer and keyboard routes.
fn action(
    id: impl Into<gpui::ElementId>,
    label: impl Into<SharedString>,
    t: Theme,
) -> Stateful<Div> {
    row()
        .id(id)
        .role(Role::Button)
        .aria_label(label)
        .focusable()
        .tab_stop(true)
        .cursor_pointer()
        .rounded(px(8.))
        .flex_none()
        .justify_center()
        .hover(move |e| e.bg(rgb(t.raised)).text_color(rgb(t.text)))
        .focus_visible(move |e| e.bg(rgb(t.primary.soft)).text_color(rgb(t.primary.text)))
}

fn icon(
    id: impl Into<gpui::ElementId>,
    label: &'static str,
    glyph: Glyph,
    t: Theme,
) -> Stateful<Div> {
    action(id, label, t)
        .size(px(30.))
        .text_color(rgb(t.muted))
        .child(
            glyph
                .draw(17.)
                .text_color(rgb(if matches!(glyph, Glyph::HeartFull) {
                    t.danger.solid
                } else {
                    t.muted
                })),
        )
}

fn heading(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(27.))
        .line_height(px(34.))
        .font_weight(Weight::BOLD)
        .child(text.into())
}

fn surface(t: Theme) -> Div {
    stack()
        .bg(rgb(t.surface))
        .border_1()
        .border_color(rgb(t.border))
        .rounded(px(14.))
        .p(px(18.))
}

impl Studio {
    fn navigation(&self, t: Theme, cx: &Context<Self>) -> Div {
        let link = |page: Page, glyph: Glyph, count: Option<usize>| {
            let active = self.page == page;
            action(page.name(), page.name(), t)
                .w_full()
                .h(px(34.))
                .px(px(11.))
                .gap(px(11.))
                .text_size(px(13.5))
                .text_color(rgb(t.muted))
                .font_weight(Weight::MEDIUM)
                .when(active, |e| {
                    e.bg(rgb(t.primary.soft))
                        .text_color(rgb(t.primary.text))
                        .font_weight(Weight::SEMIBOLD)
                })
                .on_click(cx.listener(move |v, _, w, cx| v.navigate(page, None, w, cx)))
                .child(glyph.draw(17.).text_color(rgb(if active {
                    t.primary.text
                } else {
                    t.muted
                })))
                .child(div().flex_1().child(page.name()))
                .when_some(count, |e, n| {
                    e.child(div().text_size(px(12.)).child(n.to_string()))
                })
        };
        stack()
            .gap(px(3.))
            .child(link(Page::Home, Glyph::Home, None))
            .child(link(Page::All, Glyph::Stack, Some(ALL.len())))
            .child(link(
                Page::Favorites,
                Glyph::Heart,
                Some(self.prefs.favorites.len()),
            ))
            .child(
                muted(t)
                    .px(px(11.))
                    .pt(px(17.))
                    .pb(px(5.))
                    .font_weight(Weight::SEMIBOLD)
                    .text_size(px(11.))
                    .child("CATEGORIES"),
            )
            .children(GROUPS.map(|group| {
                link(
                    Page::Category(group),
                    Glyph::Group(group),
                    Some(group.members().count()),
                )
            }))
    }

    pub(super) fn sidebar(&self, t: Theme, cx: &Context<Self>) -> Div {
        div()
            .w(px(212.))
            .flex_none()
            .h_full()
            .flex()
            .flex_col()
            .border_r_1()
            .border_color(rgb(t.border))
            .bg(rgb(t.surface))
            .child(
                row()
                    .h(px(64.))
                    .flex_none()
                    .px(px(20.))
                    .gap(px(9.))
                    .child(
                        row()
                            .size(px(32.))
                            .justify_center()
                            .rounded(px(9.))
                            .bg(rgb(t.primary.solid))
                            .text_color(rgb(0xffffff))
                            .child(Glyph::Logo.draw(23.).text_color(rgb(0xffffff))),
                    )
                    .child(
                        row()
                            .gap(px(4.))
                            .text_size(px(17.))
                            .child(div().font_weight(Weight::BOLD).child("Flowbite"))
                            .child(div().text_color(rgb(t.muted)).child("Studio")),
                    ),
            )
            .child(
                div()
                    .id("navigation")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(px(12.))
                    .child(self.navigation(t, cx)),
            )
            .child(
                div()
                    .flex_none()
                    .border_t_1()
                    .border_color(rgb(t.border))
                    .p(px(11.))
                    .child(
                        action("project", "Open gpui-flowbite on GitHub", t)
                            .px(px(10.))
                            .py(px(6.))
                            .w_full()
                            .on_click(|_, _, cx| cx.open_url(REPOSITORY))
                            .child(
                                stack()
                                    .flex_1()
                                    .gap(px(2.))
                                    .child(
                                        div()
                                            .text_size(px(13.))
                                            .font_weight(Weight::SEMIBOLD)
                                            .child("gpui-flowbite"),
                                    )
                                    .child(muted(t).text_size(px(12.)).child(concat!(
                                        "v",
                                        env!("CARGO_PKG_VERSION"),
                                        "   ·   GitHub"
                                    ))),
                            )
                            .child(Glyph::External.draw(16.).text_color(rgb(t.muted))),
                    ),
            )
    }

    pub(super) fn top_bar(&self, rail: bool, width: f32, t: Theme, cx: &Context<Self>) -> Div {
        let compact = width < 620.;
        let mode = |dark: bool, name: &'static str, glyph: Glyph| {
            let active = self.prefs.dark == dark;
            action(name, name, t)
                .debug_selector(move || name.to_string())
                .aria_selected(active)
                .h(px(31.))
                .px(px(if compact { 8. } else { 12. }))
                .gap(px(7.))
                .text_size(px(13.))
                .font_weight(Weight::SEMIBOLD)
                .text_color(rgb(t.muted))
                .when(active, |e| {
                    e.bg(rgb(t.surface)).shadow_sm().text_color(rgb(t.text))
                })
                .on_click(cx.listener(move |v, _, _, cx| {
                    v.prefs.dark = dark;
                    v.update_preferences(cx);
                }))
                .child(
                    glyph
                        .draw(16.)
                        .text_color(rgb(if active { t.text } else { t.muted })),
                )
                .when(!compact, |e| e.child(name))
        };
        row()
            .flex_none()
            .h(px(64.))
            .bg(rgb(t.surface))
            .border_b_1()
            .border_color(rgb(t.border))
            .px(px(if compact { 14. } else { 26. }))
            .gap(px(12.))
            .when(!rail, |e| {
                e.child(
                    action("menu", "Browse categories", t)
                        .size(px(32.))
                        .child(Icon::Menu.svg(20.).text_color(rgb(t.text)))
                        .on_click(cx.listener(|v, _, _, cx| {
                            v.layer = Some(Layer::Menu);
                            cx.notify();
                        })),
                )
            })
            .child(
                action("search", "Search components", t)
                    .h(px(36.))
                    .px(px(11.))
                    .gap(px(9.))
                    .bg(rgb(t.canvas))
                    .border_1()
                    .border_color(rgb(t.border))
                    .text_color(rgb(t.muted))
                    .w(px(if compact { 172. } else { 325. }))
                    .text_size(px(13.))
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.layer = Some(Layer::Search);
                        cx.notify();
                    }))
                    .child(Icon::Search.svg(17.).text_color(rgb(t.muted)))
                    .child(div().flex_1().child(if compact {
                        "Search…"
                    } else {
                        "Search components…"
                    }))
                    .when(!compact, |e| {
                        e.child(
                            div()
                                .text_size(px(11.))
                                .font_weight(Weight::MEDIUM)
                                .bg(rgb(t.surface))
                                .border_1()
                                .border_color(rgb(t.border))
                                .rounded(px(5.))
                                .px(px(5.))
                                .py(px(1.))
                                .child(format!("{MOD} K")),
                        )
                    }),
            )
            .child(div().flex_1())
            .child(
                row()
                    .flex_none()
                    .gap(px(2.))
                    .p(px(3.))
                    .bg(rgb(t.raised))
                    .rounded(px(10.))
                    .child(mode(false, "Light", Glyph::Sun))
                    .child(mode(true, "Dark", Glyph::Moon)),
            )
            .child(div().flex_none().w(px(1.)).h(px(21.)).bg(rgb(t.border)))
            .child(
                icon("preferences", "Customize appearance", Glyph::Sliders, t)
                    .size(px(34.))
                    .on_click(cx.listener(|v, _, _, cx| {
                        v.layer = Some(Layer::Preferences);
                        cx.notify();
                    })),
            )
    }

    fn heart(&self, item: C, t: Theme, cx: &Context<Self>) -> Stateful<Div> {
        let saved = self.prefs.favorites.contains(&item);
        icon(
            ("favorite", item as usize),
            if saved {
                "Remove from favorites"
            } else {
                "Add to favorites"
            },
            if saved {
                Glyph::HeartFull
            } else {
                Glyph::Heart
            },
            t,
        )
        .when(saved, |e| e.text_color(rgb(t.danger.solid)))
        .on_click(cx.listener(move |v, _, _, cx| v.toggle_favorite(item, cx)))
    }

    fn tile(&self, item: C, t: Theme, cx: &Context<Self>) -> Div {
        let open =
            move |v: &mut Self, _: &gpui::ClickEvent, w: &mut Window, cx: &mut Context<Self>| {
                v.navigate(v.page, Some(item), w, cx)
            };
        let header = row()
            .gap(px(2.))
            .child(
                action(("open", item as usize), item.name(), t)
                    .debug_selector(move || format!("open-{}", item.name()))
                    .font_weight(Weight::SEMIBOLD)
                    .text_size(px(16.))
                    .h(px(30.))
                    .on_click(cx.listener(open))
                    .child(item.title()),
            )
            .child(div().flex_1())
            .child(self.heart(item, t, cx))
            .child(
                icon(
                    ("source", item as usize),
                    "Inspect preview and Rust code",
                    Glyph::Code,
                    t,
                )
                .on_click(cx.listener(open)),
            );
        surface(t)
            .py(px(14.))
            .gap(px(10.))
            .flex_1()
            .min_w_0()
            .child(header)
            .child(
                div()
                    .id(("demo", item as usize))
                    .flex()
                    .flex_col()
                    .flex_grow(1.)
                    .justify_center()
                    .min_h(px(130.))
                    .debug_selector(move || format!("demo-{}", item.name()))
                    .child(self.preview(item, t, cx)),
            )
    }

    fn directory(&self, items: &[C], inside: f32, t: Theme, cx: &Context<Self>) -> Div {
        let cols = if inside >= 800. {
            3
        } else if inside >= 580. {
            2
        } else {
            1
        };
        stack()
            .child(
                SearchInput::new(
                    "filter",
                    "Filter by component or category",
                    self.filter.clone(),
                )
                .placeholder("Try button, forms or data")
                .on_change(cx.listener(|v, s: &SharedString, _, cx| {
                    v.filter = s.clone();
                    cx.notify();
                })),
            )
            .when(items.is_empty(), |e| {
                e.child(muted(t).child("No matches. Try a shorter name or another category."))
            })
            .children(items.chunks(cols).map(|chunk| {
                div()
                    .flex()
                    .gap(px(12.))
                    .children(chunk.iter().copied().map(|item| {
                        row()
                            .flex_1()
                            .gap(px(3.))
                            .border_1()
                            .border_color(rgb(t.border))
                            .rounded(px(10.))
                            .bg(rgb(t.surface))
                            .p(px(7.))
                            .child(
                                action(("go", item as usize), item.name(), t)
                                    .flex_1()
                                    .justify_start()
                                    .p(px(8.))
                                    .on_click(cx.listener(move |v, _, w, cx| {
                                        v.navigate(v.page, Some(item), w, cx)
                                    }))
                                    .child(
                                        Glyph::Group(item.group())
                                            .draw(18.)
                                            .text_color(rgb(t.primary.text)),
                                    )
                                    .child(
                                        stack()
                                            .gap(px(2.))
                                            .child(
                                                div()
                                                    .font_weight(Weight::SEMIBOLD)
                                                    .child(item.name()),
                                            )
                                            .child(
                                                muted(t)
                                                    .text_size(px(12.))
                                                    .child(item.group().name()),
                                            ),
                                    ),
                            )
                            .child(self.heart(item, t, cx))
                    }))
                    .children((chunk.len()..cols).map(|_| div().flex_1().p(px(8.))))
            }))
    }

    pub(super) fn collection(&self, inside: f32, t: Theme, cx: &Context<Self>) -> Div {
        let items = self.items();
        let home = self.page == Page::Home;
        let title = if home {
            "Component gallery"
        } else {
            self.page.name()
        };
        let sub = match self.page {
            Page::Home => format!("Explore {} native components for GPUI.", ALL.len()),
            Page::All => format!("Showing {} of {} components", items.len(), ALL.len()),
            Page::Favorites => "Use the heart on a component to keep it here.".to_string(),
            Page::Category(_) => format!(
                "{} components  ·  Select a title to inspect its Rust code.",
                items.len()
            ),
        };
        let browse = Button::new("browse", "Browse all")
            .size(ControlSize::Small)
            .trailing(Icon::Arrow.svg(16.).text_color(rgb(t.primary.on_solid)))
            .on_click(cx.listener(|v, _, w, cx| v.navigate(Page::All, None, w, cx)));
        let mut root = stack()
            .gap(px(16.))
            .child(
                row()
                    .justify_between()
                    .flex_wrap()
                    .child(
                        stack()
                            .gap(px(3.))
                            .child(heading(title))
                            .child(muted(t).text_size(px(14.)).child(sub)),
                    )
                    .when(
                        home || (self.page == Page::Favorites && items.is_empty()),
                        |e| e.child(browse),
                    ),
            )
            .when(self.save_failed, |e| {
                e.child(muted(t).child("Preferences could not be saved on this device."))
            });
        if self.page == Page::All {
            return root.child(self.directory(&items, inside, t, cx));
        }
        if items.is_empty() {
            return root.child(
                surface(t)
                    .items_center()
                    .py(px(44.))
                    .child(Glyph::Heart.draw(28.).text_color(rgb(t.muted)))
                    .child("No favorites yet"),
            );
        }
        // Full-width controls get a row to themselves. Keep narrower samples side by side.
        let cols = if home && inside >= 838. {
            3
        } else if inside >= 620. {
            2
        } else {
            1
        };
        let mut i = 0;
        while i < items.len() {
            let mut n = 1;
            if !items[i].needs_width() {
                while n < cols && i + n < items.len() && !items[i + n].needs_width() {
                    n += 1;
                }
            }
            root = root.child(
                div()
                    .flex()
                    .gap(px(16.))
                    .min_w_0()
                    .children(items[i..i + n].iter().map(|&c| self.tile(c, t, cx))),
            );
            i += n;
        }
        root.when(home, |e| {
            e.child(
                row()
                    .justify_center()
                    .flex_wrap()
                    .mt(px(2.))
                    .text_size(px(12.))
                    .text_color(rgb(t.muted))
                    .child(Glyph::Code.draw(15.).text_color(rgb(t.muted)))
                    .child("View source")
                    .child(
                        div()
                            .ml(px(12.))
                            .child(Glyph::Heart.draw(15.).text_color(rgb(t.muted))),
                    )
                    .child("Save favorite")
                    .child(div().ml(px(12.)).child(Kbd::new(format!("{MOD} Shift L"))))
                    .child("Change theme"),
            )
        })
    }

    pub(super) fn inspector(&self, item: C, t: Theme, cx: &Context<Self>) -> Div {
        let items = self.items();
        let current = items.iter().position(|&c| c == item);
        let step = |id: &'static str, glyph: Icon, delta: isize| {
            let target = current
                .and_then(|i| i.checked_add_signed(delta))
                .and_then(|i| items.get(i).copied());
            Button::icon_only(id, id, glyph)
                .size(ControlSize::Small)
                .variant(ButtonVariant::Outline)
                .tone(Tone::Neutral)
                .disabled(target.is_none())
                .on_click(cx.listener(move |v, _, w, cx| {
                    if let Some(s) = target {
                        v.navigate(v.page, Some(s), w, cx)
                    }
                }))
        };
        let file = demos::source_file(item);
        let docs = format!(
            "https://docs.rs/gpui-flowbite/latest/gpui_flowbite/struct.{}.html",
            item.name()
        );
        stack()
            .gap(px(15.))
            .child(
                row()
                    .child(
                        action("back", "Back to collection", t)
                            .text_color(rgb(t.primary.text))
                            .p(px(4.))
                            .on_click(cx.listener(|v, _, w, cx| v.navigate(v.page, None, w, cx)))
                            .child(Glyph::Back.draw(16.).text_color(rgb(t.primary.text)))
                            .child(self.page.name()),
                    )
                    .child(div().flex_1())
                    .child(self.heart(item, t, cx))
                    .child(step("Previous", Icon::Left, -1))
                    .child(step("Next", Icon::Right, 1)),
            )
            .child(
                row()
                    .flex_wrap()
                    .child(heading(item.name()))
                    .child(Badge::new(item.group().name()).pill())
                    .child(div().flex_1())
                    .child(
                        action("docs", "Open API documentation", t)
                            .text_color(rgb(t.primary.text))
                            .p(px(5.))
                            .child("API docs")
                            .child(Glyph::External.draw(17.).text_color(rgb(t.primary.text)))
                            .on_click(move |_, _, cx| cx.open_url(&docs)),
                    ),
            )
            .child(muted(t).text_size(px(14.)).child(item.hint()))
            .child(
                surface(t).py(px(26.)).child(
                    div()
                        .id(("detail", item as usize))
                        .debug_selector(move || item.name().to_string())
                        .w_full()
                        .mx_auto()
                        .max_w(px(if item.needs_width() { 850. } else { 485. }))
                        .child(self.preview(item, t, cx)),
                ),
            )
            .child(
                surface(t)
                    .child(
                        row()
                            .justify_between()
                            .flex_wrap()
                            .child(
                                div()
                                    .font_weight(Weight::SEMIBOLD)
                                    .text_size(px(16.))
                                    .child("Example source"),
                            )
                            .child(
                                action("file", "Open source file on GitHub", t)
                                    .text_size(px(13.))
                                    .text_color(rgb(t.primary.text))
                                    .on_click(move |_, _, cx| {
                                        cx.open_url(&format!(
                                            "{REPOSITORY}/blob/main/examples/studio/{file}"
                                        ))
                                    })
                                    .child(file)
                                    .child(
                                        Glyph::External.draw(16.).text_color(rgb(t.primary.text)),
                                    ),
                            ),
                    )
                    .child(muted(t).child("This excerpt uses Studio’s view state and listeners."))
                    .child(
                        CodeBlock::new("snippet", demos::source(item))
                            .language("Rust")
                            .line_numbers(true),
                    ),
            )
    }

    pub(super) fn overlay(&self, t: Theme, cx: &Context<Self>) -> Option<AnyElement> {
        let close = cx.listener(|v, _: &(), _, cx| {
            v.layer = None;
            cx.notify();
        });
        Some(match self.layer? {
            Layer::Menu => Drawer::new("mobile", "Flowbite Studio", close)
                .width(280)
                .side(gpui_flowbite::Side::Left)
                .child(self.navigation(t, cx))
                .into_any_element(),
            Layer::Search => {
                let mut entries = ALL.to_vec();
                entries.sort_by_key(|s| s.name());
                let names = entries
                    .iter()
                    .map(|s| {
                        if s.title() == s.name() {
                            format!("{}  ·  {}", s.name(), s.group().name())
                        } else {
                            format!("{}  ·  {}", s.name(), s.title())
                        }
                    })
                    .collect::<Vec<_>>();
                CommandPalette::new(
                    "quick-find",
                    names,
                    cx.listener(move |v, i: &usize, w, cx| {
                        let item = entries[*i];
                        v.navigate(Page::Category(item.group()), Some(item), w, cx);
                    }),
                    close,
                )
                .into_any_element()
            }
            Layer::Dialog => Modal::new("dialog", "Save a copy?", close)
                .child("This sample keeps a copy in memory until you close Studio.")
                .child(
                    row()
                        .justify_end()
                        .child(
                            Button::new("cancel", "Cancel")
                                .variant(ButtonVariant::Ghost)
                                .tone(Tone::Neutral)
                                .on_click(cx.listener(|v, _, _, cx| {
                                    v.layer = None;
                                    cx.notify();
                                })),
                        )
                        .child(Button::new("confirm", "Save copy").on_click(cx.listener(
                            |v, _, _, cx| {
                                v.demo.copies += 1;
                                v.layer = None;
                                cx.notify();
                            },
                        ))),
                )
                .into_any_element(),
            Layer::Drawer => Drawer::new("folders", "Folders", close)
                .child(
                    Sidebar::new("folders", demos::FOLDERS, self.demo.folder)
                        .on_change(demos::bind(cx, |d| &mut d.folder)),
                )
                .into_any_element(),
            Layer::Preferences => {
                let toggle =
                    |id: &'static str,
                     label: &'static str,
                     state: bool,
                     field: fn(&mut Preferences) -> &mut bool| {
                        Toggle::new(id, label, state).on_change(cx.listener(
                            move |v, x: &bool, _, cx| {
                                *field(&mut v.prefs) = *x;
                                v.update_preferences(cx);
                            },
                        ))
                    };
                Drawer::new("settings", "Appearance", close)
                    .width(365)
                    .child(
                        row()
                            .child(Glyph::Swatches.draw(18.).text_color(rgb(t.text)))
                            .child("Accent color"),
                    )
                    .child(
                        ColorPicker::new("accent", "Studio accent", ACCENTS[self.prefs.accent])
                            .colors(ACCENTS)
                            .on_change(cx.listener(|v, x: &u32, _, cx| {
                                if let Some(i) = ACCENTS.iter().position(|c| c == x) {
                                    v.prefs.accent = i;
                                    v.update_preferences(cx);
                                }
                            })),
                    )
                    .child(toggle("night", "Dark theme", self.prefs.dark, |p| {
                        &mut p.dark
                    }))
                    .child(toggle(
                        "dense",
                        "Compact controls",
                        self.prefs.compact,
                        |p| &mut p.compact,
                    ))
                    .child(Divider::new().label("Built-in labels"))
                    .child(toggle(
                        "spanish",
                        "Spanish labels",
                        self.prefs.spanish,
                        |p| &mut p.spanish,
                    ))
                    .child(toggle(
                        "rtl",
                        "Mirror directional controls",
                        self.prefs.rtl,
                        |p| &mut p.rtl,
                    ))
                    .child(muted(t).child(
                        "Try the calendar, stepper and pagination to compare these settings.",
                    ))
                    .child(Divider::new().label("Shortcuts"))
                    .child(
                        row()
                            .child(Kbd::new(format!("{MOD} K")))
                            .child("Quick search"),
                    )
                    .child(
                        row()
                            .child(Kbd::new(format!("{MOD} Shift L")))
                            .child("Change theme"),
                    )
                    .child(row().child(Kbd::new("Alt ←")).child("Back to collection"))
                    .child(row().child(Kbd::new("Tab")).child("Move focus"))
                    .child(
                        row().child(
                            Button::new("reset", "Reset appearance")
                                .variant(ButtonVariant::Outline)
                                .on_click(cx.listener(|v, _, _, cx| {
                                    let favorites = std::mem::take(&mut v.prefs.favorites);
                                    v.prefs = Preferences {
                                        favorites,
                                        ..Default::default()
                                    };
                                    v.update_preferences(cx);
                                })),
                        ),
                    )
                    .into_any_element()
            }
        })
    }
}
