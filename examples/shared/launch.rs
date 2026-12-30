//! Minimal platform glue shared by the three runnable example apps.
use super::shared::{NAMES, Workspace};
use gpui::{
    App, Bounds, Context, Entity, KeyBinding, TitlebarOptions, Window, WindowBounds, WindowOptions,
    actions, div, prelude::*, px, rgb, size,
};
use gpui_flowbite::Theme;
actions!(demo, [Next, Previous]);
struct Root(Entity<Workspace>);
impl Render for Root {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("app")
            .size_full()
            .overflow_y_scroll()
            .bg(rgb(Theme::current(cx).canvas))
            .p(px(22.))
            .on_action(cx.listener(|_, _: &Next, w, cx| w.focus_next(cx)))
            .on_action(cx.listener(|_, _: &Previous, w, cx| w.focus_prev(cx)))
            .child(self.0.clone())
    }
}
pub fn run(index: usize) {
    gpui_platform::application().run(move |cx: &mut App| {
        cx.bind_keys([
            KeyBinding::new("tab", Next, None),
            KeyBinding::new("shift-tab", Previous, None),
        ]);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let bounds = Bounds::centered(None, size(px(930.), px(820.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some(NAMES[index].into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            move |_, cx| cx.new(|cx| Root(cx.new(|_| Workspace::new(index)))),
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
