//! Flowbite Studio. Run with cargo run --locked --example studio.
//! Ctrl/Cmd+K opens quick search. Ctrl/Cmd+Shift+L switches the entire theme.
#![cfg_attr(all(target_os = "windows", not(test)), windows_subsystem = "windows")]

#[path = "studio/art.rs"]
mod art;
#[path = "studio/catalog.rs"]
mod catalog;
#[path = "studio/demos.rs"]
mod demos;
#[path = "studio/playback.rs"]
mod playback;
#[path = "studio/preferences.rs"]
mod preferences;
#[path = "studio/shell.rs"]
mod shell;
#[cfg(test)]
#[path = "studio/tests.rs"]
mod tests;

use catalog::{ALL, Component as C, FEATURED, Group};
use gpui::{
    App, Bounds, Context, Div, FocusHandle, KeyBinding, SharedString, TitlebarOptions, Window,
    WindowBounds, WindowOptions, actions, div, prelude::*, px, rgb, size,
};
use gpui_flowbite::Theme;
use preferences::Preferences;

const REPOSITORY: &str = "https://github.com/ParallelCodigo/gpui-flowbite";
const LAUNCH: &str = "cargo run --locked --example studio";
const MOD: &str = if cfg!(target_os = "macos") {
    "Cmd"
} else {
    "Ctrl"
};

actions!(
    studio,
    [NextFocus, PreviousFocus, Find, SwitchTheme, GoBack]
);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Page {
    Home,
    All,
    Favorites,
    Category(Group),
}

impl Page {
    fn name(self) -> &'static str {
        match self {
            Self::Home => "Overview",
            Self::All => "All components",
            Self::Favorites => "Favorites",
            Self::Category(group) => group.name(),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Layer {
    Search,
    Preferences,
    Menu,
    Dialog,
    Drawer,
}

struct Studio {
    focus: FocusHandle,
    prefs: Preferences,
    page: Page,
    detail: Option<C>,
    filter: SharedString,
    layer: Option<Layer>,
    demo: demos::Demo,
    player: playback::Player,
    save_failed: bool,
}

fn row() -> Div {
    div().flex().items_center().gap(px(10.)).min_w_0()
}
fn stack() -> Div {
    div().flex().flex_col().min_w_0().gap(px(12.))
}
fn muted(t: Theme) -> Div {
    div().text_color(rgb(t.muted)).text_size(px(13.))
}

impl Studio {
    fn new(window: &mut Window, cx: &mut Context<Self>, prefs: Preferences) -> Self {
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        prefs.install(cx);
        Self {
            focus,
            prefs,
            page: Page::Home,
            detail: None,
            filter: "".into(),
            layer: None,
            demo: demos::Demo::new(),
            player: Default::default(),
            save_failed: false,
        }
    }

    fn update_preferences(&mut self, cx: &mut Context<Self>) {
        self.prefs.install(cx);
        // Test windows must never change the preferences of an installed copy.
        if !cfg!(test) {
            self.save_failed = self.prefs.save().is_err();
        }
        cx.notify();
    }

    fn items(&self) -> Vec<C> {
        match self.page {
            Page::Home => FEATURED.to_vec(),
            Page::All => {
                let mut items = ALL
                    .iter()
                    .copied()
                    .filter(|s| s.matches(&self.filter))
                    .collect::<Vec<_>>();
                items.sort_by_key(|s| s.name());
                items
            }
            Page::Favorites => ALL
                .iter()
                .copied()
                .filter(|s| self.prefs.favorites.contains(s))
                .collect(),
            Page::Category(group) => group.members().collect(),
        }
    }

    fn navigate(&mut self, page: Page, detail: Option<C>, w: &mut Window, cx: &mut Context<Self>) {
        if self.page != page {
            self.filter = "".into();
        }
        self.player.pause(cx);
        self.layer = None;
        self.page = page;
        self.detail = detail;
        w.focus(&self.focus, cx);
        cx.notify();
    }

    fn toggle_favorite(&mut self, s: C, cx: &mut Context<Self>) {
        if !self.prefs.favorites.remove(&s) {
            self.prefs.favorites.insert(s);
        }
        self.update_preferences(cx);
    }
}

impl Render for Studio {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::current(cx);
        let width = f32::from(w.viewport_size().width);
        let rail = width >= 910.;
        let content_width = if rail { width - 212. } else { width };
        let padding = if content_width >= 710. { 26. } else { 16. };
        let inside = (content_width - 2. * padding).min(1290.);
        let content = if let Some(item) = self.detail {
            self.inspector(item, t, cx)
        } else {
            self.collection(inside, t, cx)
        };
        // A separate scroll identity per view keeps the toolbar and rail stationary.
        let scroll_id = format!("body-{:?}-{:?}", self.page, self.detail);
        div()
            .id("studio")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .bg(rgb(t.canvas))
            .text_color(rgb(t.text))
            .text_size(px(14.))
            .when(cfg!(target_os = "windows"), |e| e.font_family("Segoe UI"))
            .on_action(cx.listener(|_, _: &NextFocus, w, cx| w.focus_next(cx)))
            .on_action(cx.listener(|_, _: &PreviousFocus, w, cx| w.focus_prev(cx)))
            .on_action(cx.listener(|this, _: &Find, _, cx| {
                if this.layer.is_none() {
                    this.layer = Some(Layer::Search);
                    cx.notify();
                }
            }))
            .on_action(cx.listener(|this, _: &SwitchTheme, _, cx| {
                this.prefs.dark = !this.prefs.dark;
                this.update_preferences(cx);
            }))
            .on_action(cx.listener(|this, _: &GoBack, w, cx| {
                if this.layer.is_none() && this.detail.is_some() {
                    this.navigate(this.page, None, w, cx);
                }
            }))
            .when(rail, |e| e.child(self.sidebar(t, cx)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .flex_col()
                    .child(self.top_bar(rail, content_width, t, cx))
                    .child(
                        div()
                            .id(SharedString::from(scroll_id))
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(
                                div()
                                    .px(px(padding))
                                    .py(px(20.))
                                    .child(div().mx_auto().max_w(px(1290.)).child(content)),
                            ),
                    ),
            )
            .children(self.overlay(t, cx))
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        cx.bind_keys([
            KeyBinding::new("tab", NextFocus, None),
            KeyBinding::new("shift-tab", PreviousFocus, None),
            KeyBinding::new("ctrl-k", Find, None),
            KeyBinding::new("cmd-k", Find, None),
            KeyBinding::new("ctrl-shift-l", SwitchTheme, None),
            KeyBinding::new("cmd-shift-l", SwitchTheme, None),
            KeyBinding::new("alt-left", GoBack, None),
        ]);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let mut initial = size(px(1230.), px(820.));
        if let Some(display) = cx.primary_display() {
            let screen = display.bounds().size;
            initial.width = initial.width.min(screen.width - px(56.));
            initial.height = initial.height.min(screen.height - px(112.));
        }
        let bounds = Bounds::centered(None, initial, cx);
        let mut preferences = Preferences::load();
        let mut component = None;
        // Reproducible launch views for documentation and first-run comparisons.
        for arg in std::env::args().skip(1) {
            match arg.as_str() {
                "--dark" => preferences.dark = true,
                "--light" => preferences.dark = false,
                option => {
                    if let Some(name) = option.strip_prefix("--component=") {
                        component = ALL
                            .iter()
                            .copied()
                            .find(|c| c.name().eq_ignore_ascii_case(name));
                    }
                }
            }
        }
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(size(px(470.), px(420.))),
                titlebar: Some(TitlebarOptions {
                    title: Some("Flowbite Studio".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |w, cx| {
                cx.new(|cx| {
                    let mut view = Studio::new(w, cx, preferences);
                    if let Some(item) = component {
                        view.page = Page::Category(item.group());
                        view.detail = Some(item);
                    }
                    view
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
