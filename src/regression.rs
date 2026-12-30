//! Regression checks on GPUI's deterministic platform. No display server is required.
use crate::*;
#[cfg(debug_assertions)]
use gpui::point;
use gpui::{Context, SharedString, TestAppContext, Window, div, prelude::*, px};

#[test]
fn validation_handles_user_perceived_characters() {
    let validate = Validator::default()
        .required("required")
        .min_length(2, "short")
        .rule(|s| !s.contains('!'), "punctuation");
    assert_eq!(validate.check("  ").unwrap().as_ref(), "required");
    assert_eq!(validate.check("e\u{301}").unwrap().as_ref(), "short");
    assert!(validate.check("e\u{301}🌻").is_none());
    assert_eq!(validate.check("ok!").unwrap().as_ref(), "punctuation");
}

#[derive(Default)]
struct Form {
    value: SharedString,
    tags: Vec<SharedString>,
    choice: Option<usize>,
    segment: usize,
    menu: Option<usize>,
}
impl Render for Form {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let slot = |name: &'static str| div().w(px(320.)).debug_selector(|| name.to_owned());
        div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(slot("segment").child(
                SegmentedControl::new("tabs", ["A", "B", "C"], self.segment).on_change(
                    cx.listener(|v, i: &usize, _, cx| {
                        v.segment = *i;
                        cx.notify();
                    }),
                ),
            ))
            .child(
                slot("tags").child(TagInput::new("tags", "Tags", self.tags.clone()).on_change(
                    cx.listener(|v, items: &Vec<SharedString>, _, cx| {
                        v.tags = items.clone();
                        cx.notify();
                    }),
                )),
            )
            .child(
                slot("menu").child(
                    ContextMenu::new(
                        "menu",
                        "Actions",
                        ["One", "Two"],
                        div().h(px(38.)).child("Target"),
                    )
                    .on_select(cx.listener(|v, i: &usize, _, cx| {
                        v.menu = Some(*i);
                        cx.notify();
                    })),
                ),
            )
            .child(
                slot("search").child(
                    Combobox::new(
                        "combo",
                        "Find",
                        self.value.clone(),
                        ["Beta", "Alpha", "Alpine"],
                    )
                    .on_change(cx.listener(|v, s: &SharedString, _, cx| {
                        v.value = s.clone();
                        cx.notify();
                    }))
                    .on_select(cx.listener(|v, i: &usize, _, cx| {
                        v.choice = Some(*i);
                        cx.notify();
                    })),
                ),
            )
    }
}
#[cfg(debug_assertions)]
fn focus(cx: &mut gpui::VisualTestContext, slot: &'static str) {
    let b = cx.debug_bounds(slot).unwrap();
    cx.simulate_click(
        point(b.left() + px(15.), b.bottom() - px(18.)),
        Default::default(),
    );
    cx.run_until_parked();
}
#[cfg(debug_assertions)]
#[gpui::test]
fn filter_and_submit_original_index(cx: &mut TestAppContext) {
    let (v, cx) = cx.add_window_view(|_, _| Form::default());
    // Click inside the editor, beyond the search action at the leading edge.
    let b = cx.debug_bounds("search").unwrap();
    cx.simulate_click(
        point(b.left() + px(105.), b.bottom() - px(18.)),
        Default::default(),
    );
    cx.simulate_keystrokes("a l down enter");
    assert_eq!(v.read_with(cx, |v, _| v.value.to_string()), "al");
    assert_eq!(v.read_with(cx, |v, _| v.choice), Some(2));
}
#[cfg(debug_assertions)]
#[gpui::test]
fn tags_ignore_duplicates_and_allow_removal(cx: &mut TestAppContext) {
    let (v, cx) = cx.add_window_view(|_, _| Form::default());
    focus(cx, "tags");
    cx.simulate_keystrokes("a b enter a b enter");
    assert_eq!(
        v.read_with(cx, |v, _| v.tags.clone()),
        [SharedString::from("ab")]
    );
    focus(cx, "tags");
    assert!(v.read_with(cx, |v, _| v.tags.is_empty()));
}
#[cfg(debug_assertions)]
#[gpui::test]
fn rtl_reverses_horizontal_arrow_navigation(cx: &mut TestAppContext) {
    let (v, cx) = cx.add_window_view(|_, _| Form::default());
    focus(cx, "segment");
    cx.simulate_keystrokes("home right");
    assert_eq!(v.read_with(cx, |v, _| v.segment), 1);
    cx.update(|_, cx| Locale::default().right_to_left(true).install(cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("right");
    assert_eq!(v.read_with(cx, |v, _| v.segment), 0);
}
#[cfg(debug_assertions)]
#[gpui::test]
fn context_menu_accept_and_escape(cx: &mut TestAppContext) {
    let (v, cx) = cx.add_window_view(|_, _| Form::default());
    focus(cx, "menu");
    cx.simulate_keystrokes("shift-f10 down escape");
    assert!(v.read_with(cx, |v, _| v.menu.is_none()));
    let p = cx.debug_bounds("menu").unwrap().center();
    cx.simulate_mouse_down(p, gpui::MouseButton::Right, Default::default());
    cx.simulate_mouse_up(p, gpui::MouseButton::Right, Default::default());
    cx.simulate_keystrokes("down enter");
    assert_eq!(v.read_with(cx, |v, _| v.menu), Some(1));
}
#[gpui::test]
fn translations_fallback_and_empty_states(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Form::default());
    cx.update(|_, cx| {
        Locale::spanish().with("Close", "Salir").install(cx);
        assert_eq!(Locale::text(cx, "Close").as_ref(), "Salir");
        assert_eq!(Locale::text(cx, "January").as_ref(), "Enero");
        assert_eq!(Locale::text(cx, "Missing").as_ref(), "Missing");
    });
    cx.run_until_parked();
}
#[cfg(feature = "desktop")]
mod desktop {
    use super::*;
    use gpui::{ScrollStrategy, UniformListScrollHandle};
    use std::{cell::RefCell, rc::Rc};
    #[derive(Default)]
    struct Large {
        indices: Rc<RefCell<Vec<usize>>>,
        scroll: UniformListScrollHandle,
        sort: Option<Sort>,
        selected: Option<usize>,
    }
    impl Render for Large {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let log = self.indices.clone();
            div().w(px(400.)).debug_selector(|| "grid".into()).child(
                DataTable::new("table", ["ID", "Name"], 100_000, move |i| {
                    log.borrow_mut().push(i);
                    [i.to_string(), format!("Item {i}")]
                })
                .height(200.)
                .sort(self.sort)
                .track_scroll(&self.scroll)
                .selected(self.selected)
                .on_sort(cx.listener(|v, sort: &Sort, _, cx| {
                    v.sort = Some(*sort);
                    cx.notify();
                }))
                .on_select(cx.listener(|v, i: &usize, _, cx| {
                    v.selected = Some(*i);
                    cx.notify();
                })),
            )
        }
    }
    #[gpui::test]
    fn virtualizes_one_hundred_thousand_records(cx: &mut TestAppContext) {
        let (v, cx) = cx.add_window_view(|_, _| Large::default());
        cx.run_until_parked();
        let log = v.read_with(cx, |v, _| v.indices.clone());
        assert!(log.borrow().contains(&0));
        assert!(log.borrow().len() < 64);
        log.borrow_mut().clear();
        v.update(cx, |v, cx| {
            v.scroll.scroll_to_item(99_999, ScrollStrategy::Bottom);
            cx.notify();
        });
        cx.run_until_parked();
        assert!(log.borrow().contains(&99_999), "{log:?}");
        assert!(log.borrow().len() < 64);
    }
    #[cfg(debug_assertions)]
    #[gpui::test]
    fn grid_sorts_and_selects(cx: &mut TestAppContext) {
        let (v, cx) = cx.add_window_view(|_, _| Large::default());
        let p = cx.debug_bounds("grid").unwrap().origin;
        for descending in [false, true] {
            cx.simulate_click(p + point(px(38.), px(12.)), Default::default());
            assert_eq!(
                v.read_with(cx, |v, _| v.sort),
                Some(Sort {
                    column: 0,
                    descending
                })
            );
        }
        cx.simulate_click(p + point(px(38.), px(55.)), Default::default());
        assert_eq!(v.read_with(cx, |v, _| v.selected), Some(0));
        cx.simulate_keystrokes("end");
        assert_eq!(v.read_with(cx, |v, _| v.selected), Some(99_999));
    }
    struct Palette(Option<usize>);
    impl Render for Palette {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().size_full().child(CommandPalette::new(
                "palette",
                ["Open", "Save", "Sort"],
                cx.listener(|v, i: &usize, _, cx| {
                    v.0 = Some(*i);
                    cx.notify();
                }),
                |_, _, _| {},
            ))
        }
    }
    #[gpui::test]
    fn palette_focus_and_select(cx: &mut TestAppContext) {
        let (v, cx) = cx.add_window_view(|_, _| Palette(None));
        cx.run_until_parked();
        cx.simulate_keystrokes("s down enter");
        assert_eq!(v.read_with(cx, |v, _| v.0), Some(2));
    }
}

struct Preview;
impl Render for Preview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(300.)).flex().flex_col().child(
            Card::new().child(
                div()
                    .flex()
                    .debug_selector(|| "button-size".to_owned())
                    .child(Button::new("preview", "Preview")),
            ),
        )
    }
}
#[gpui::test]
fn painted_light_dark_and_density(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Preview);
    for (theme, style) in [
        (Theme::light(), Appearance::default()),
        (Theme::dark(), Appearance::compact()),
    ] {
        cx.update(|_, cx| {
            theme.install(cx);
            style.install(cx);
        });
        cx.run_until_parked();
        // Inspect the actual scene submitted by GPUI, not the input tokens alone.
        let quads = cx.update(|w, _| w.painted_quads());
        for color in [theme.surface, theme.primary.solid] {
            assert!(
                quads
                    .iter()
                    .any(|q| q.background.as_solid() == Some(gpui::rgb(color).into())),
                "missing {color:06X}"
            );
        }
        #[cfg(debug_assertions)]
        assert_eq!(
            cx.debug_bounds("button-size").unwrap().size.height,
            px(style.control())
        );
    }
}
