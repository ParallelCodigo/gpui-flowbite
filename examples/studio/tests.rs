//! Check the actual example hierarchy, including narrow windows and keyboard input.
use super::*;
use gpui::TestAppContext;

#[test]
fn every_entry_has_a_unique_preview_and_source() {
    let mut names = std::collections::HashSet::new();
    assert_eq!(ALL.len(), 80);
    for &item in ALL {
        assert!(names.insert(item.name()));
        let src = demos::source(item);
        assert!(
            src.contains(&format!("{}::new(", item.name())),
            "missing constructor for {item:?}\n{src}"
        );
        assert!(
            !src.contains("\nC::"),
            "adjacent sample leaked into {item:?}"
        );
        assert!(item.matches(&item.title()));
    }
    assert!(C::RichTextEditor.matches("rich text"));
    assert!(!C::Badge.matches("radio"));
    assert_eq!(
        catalog::GROUPS
            .iter()
            .map(|g| g.members().count())
            .sum::<usize>(),
        ALL.len()
    );
}

#[gpui::test]
fn browse_every_category_and_inspector(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|w, cx| Studio::new(w, cx, Preferences::default()));
    for (width, dark) in [(1200., false), (500., true), (500., false), (1200., true)] {
        cx.simulate_resize(size(px(width), px(700.)));
        view.update(cx, |s, cx| {
            s.prefs.dark = dark;
            s.update_preferences(cx);
        });
        for group in catalog::GROUPS {
            view.update(cx, |s, cx| {
                s.page = Page::Category(group);
                s.detail = None;
                cx.notify();
            });
            cx.run_until_parked();
            for item in group.members() {
                view.update(cx, |s, cx| {
                    s.detail = Some(item);
                    cx.notify();
                });
                cx.run_until_parked();
                #[cfg(debug_assertions)]
                {
                    let bounds = cx
                        .debug_bounds(item.name())
                        .unwrap_or_else(|| panic!("No preview for {item:?}"));
                    assert!(
                        bounds.size.height > px(0.) && bounds.right() <= px(width),
                        "{item:?} {bounds:?}"
                    );
                }
            }
        }
        view.update(cx, |s, cx| {
            s.page = Page::All;
            s.detail = None;
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(view.read_with(cx, |s, _| s.items().len()), 80);
    }
}

#[gpui::test]
fn palette_and_escape(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|w, cx| Studio::new(w, cx, Preferences::default()));
    cx.update(|_, cx| {
        cx.bind_keys([
            KeyBinding::new("ctrl-k", Find, None),
            KeyBinding::new("alt-left", GoBack, None),
        ])
    });
    cx.simulate_keystrokes("ctrl-k");
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |s, _| s.layer), Some(Layer::Search));
    cx.simulate_keystrokes("c a r o u s e l enter");
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |s, _| s.detail), Some(C::Carousel));
    cx.simulate_keystrokes("alt-left");
    assert!(view.read_with(cx, |s, _| s.detail.is_none()));
    for layer in [
        Layer::Preferences,
        Layer::Menu,
        Layer::Dialog,
        Layer::Drawer,
        Layer::Search,
    ] {
        view.update(cx, |s, cx| {
            s.layer = Some(layer);
            cx.notify();
        });
        cx.run_until_parked();
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert!(view.read_with(cx, |s, _| s.layer.is_none()), "{layer:?}");
    }
}

#[gpui::test]
fn switching_themes_preserves_state(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|w, cx| Studio::new(w, cx, Preferences::default()));
    cx.simulate_resize(size(px(1200.), px(700.)));
    cx.update(|_, cx| cx.bind_keys([KeyBinding::new("ctrl-shift-l", SwitchTheme, None)]));
    cx.run_until_parked();
    view.update(cx, |s, cx| {
        s.toggle_favorite(C::Button, cx);
    });
    let before = cx.update(|_, cx| Theme::current(cx).canvas);
    cx.simulate_keystrokes("ctrl-shift-l");
    cx.run_until_parked();
    let after = cx.update(|_, cx| Theme::current(cx).canvas);
    assert_ne!(before, after);
    assert!(view.read_with(cx, |s, _| s.prefs.dark
        && s.prefs.favorites.contains(&C::Button)));
    cx.simulate_keystrokes("ctrl-shift-l");
    cx.run_until_parked();
    assert_eq!(before, cx.update(|_, cx| Theme::current(cx).canvas));
    #[cfg(debug_assertions)]
    {
        let button = cx.debug_bounds("demo-Button").unwrap();
        let badge = cx.debug_bounds("demo-Badge").unwrap();
        let carousel = cx.debug_bounds("demo-Carousel").unwrap();
        assert!(button.right() < badge.left());
        assert!(button.bottom() < carousel.top());
    }
}

#[cfg(debug_assertions)]
#[gpui::test]
fn click_both_theme_controls_and_open_preview(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|w, cx| Studio::new(w, cx, Preferences::default()));
    cx.simulate_resize(size(px(1200.), px(700.)));
    cx.run_until_parked();
    for (name, dark) in [("Dark", true), ("Light", false)] {
        let bounds = cx.debug_bounds(name).unwrap();
        cx.simulate_click(bounds.center(), Default::default());
        cx.run_until_parked();
        assert_eq!(view.read_with(cx, |s, _| s.prefs.dark), dark);
    }
    let button = cx.debug_bounds("open-Button").unwrap();
    cx.simulate_click(button.center(), Default::default());
    cx.run_until_parked();
    assert_eq!(view.read_with(cx, |s, _| s.detail), Some(C::Button));
}
