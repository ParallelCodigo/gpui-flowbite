//! Mount a dialog only while visible. Both variants draw above the current window.
use crate::{Button, ButtonVariant, ControlSize, Icon, Theme, Tone, controls::Handler};
use gpui::{
    AnyElement, App, ElementId, FocusHandle, FontWeight, Role, SharedString, Window, anchored,
    deferred, div, point, prelude::*, px, rgb, rgba,
};
use std::{cell::Cell, rc::Rc};

/// Window edge used by a [`Drawer`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// Slide-out panel on the left edge.
    Left,
    /// Slide-out panel on the right edge.
    Right,
}

struct Layer {
    id: ElementId,
    title: SharedString,
    close: Handler<()>,
    children: Vec<AnyElement>,
    side: Option<Side>,
    width: f32,
    light_dismiss: bool,
}

struct FocusScope {
    root: FocusHandle,
    previous: Option<FocusHandle>,
    closing: Rc<Cell<bool>>,
}
impl Layer {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let size = w.viewport_size();
        let scope = w.use_keyed_state((self.id.clone(), "scope"), cx, |w, cx| {
            let root = cx.focus_handle().tab_stop(true);
            let previous = w.focused(cx);
            let first = root.clone();
            // Focus immediately after mounting so the first Escape reaches the panel.
            w.defer(cx, move |w, cx| {
                if first.is_rendered(w) {
                    w.focus(&first, cx);
                }
            });
            // Contain focus even if the host owns Tab key bindings. Do not intercept a
            // deliberate return to the opener during dismissal.
            cx.on_focus_out(&root, w, |scope: &mut FocusScope, _, w, cx| {
                if !scope.closing.get() && scope.root.is_rendered(w) {
                    w.focus(&scope.root, cx);
                }
            })
            .detach();
            FocusScope {
                root,
                previous,
                closing: Rc::new(Cell::new(false)),
            }
        });
        let focus = scope.read(cx);
        let closing = focus.closing.clone();
        let previous = focus.previous.clone();
        let dismiss: Handler<()> = Rc::new(move |_, w, cx| {
            if closing.replace(true) {
                return;
            }
            if let Some(opener) = &previous {
                w.focus(opener, cx);
            }
            (self.close)(&(), w, cx);
        });
        let esc = dismiss.clone();
        let close = dismiss.clone();
        let mut panel = div()
            .id("panel")
            .role(Role::Dialog)
            .aria_label(self.title.clone())
            .track_focus(&focus.root)
            .tab_group()
            .occlude()
            .flex()
            .flex_col()
            .w(px(self.width).min((size.width - px(24.)).max(px(1.))))
            .text_size(px(14.))
            .bg(rgb(t.surface))
            .text_color(rgb(t.text))
            .shadow_lg()
            .on_key_down(move |key, w, cx| {
                if key.keystroke.key == "escape" {
                    cx.stop_propagation();
                    esc(&(), w, cx);
                }
            })
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_between()
                    .gap(px(8.))
                    .px(px(20.))
                    .py(px(14.))
                    .border_b_1()
                    .border_color(rgb(t.border))
                    .child(
                        div()
                            .text_size(px(17.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(self.title),
                    )
                    .child(
                        Button::icon_only("close", crate::Locale::text(cx, "Close"), Icon::Close)
                            .tone(Tone::Neutral)
                            .variant(ButtonVariant::Ghost)
                            .size(ControlSize::Small)
                            .on_click(move |_, w, cx| close(&(), w, cx)),
                    ),
            )
            .child(
                div()
                    .id("body")
                    .overflow_y_scroll()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .p(px(20.))
                    .gap(px(14.))
                    .children(self.children),
            );
        panel = if self.side.is_some() {
            panel.h_full()
        } else {
            panel.rounded(px(14.)).max_h(size.height * 0.9)
        };
        let scrim = div()
            .id("backdrop")
            .absolute()
            .inset_0()
            .occlude()
            .bg(rgba(0x0b132b80))
            .on_click(move |_, w, cx| {
                cx.stop_propagation();
                if self.light_dismiss {
                    dismiss(&(), w, cx);
                }
            });
        let stage = div()
            .id(self.id)
            .w(size.width)
            .h(size.height)
            .relative()
            .flex()
            .items_center()
            .when(self.side.is_none(), |e| e.justify_center())
            .when(self.side == Some(Side::Right), |e| e.justify_end())
            .child(scrim)
            .child(panel);
        deferred(anchored().position(point(px(0.), px(0.))).child(stage)).with_priority(10)
    }
}
macro_rules! overlay {
    ($name:ident,$side:expr,$width:expr,$docs:literal) => {
        #[doc=$docs]
        #[derive(IntoElement)]
        pub struct $name(Layer);
        impl $name {
            /// Add this element while open. On dismissal, remove it from the view and notify GPUI.
            /// The callback receives `&()` so it can be a standard `cx.listener`.
            pub fn new(
                id: impl Into<ElementId>,
                title: impl Into<SharedString>,
                on_close: impl Fn(&(), &mut Window, &mut App) + 'static,
            ) -> Self {
                Self(Layer {
                    id: id.into(),
                    title: title.into(),
                    close: Rc::new(on_close),
                    children: vec![],
                    side: $side,
                    width: $width,
                    light_dismiss: true,
                })
            }
            /// Set a preferred width in logical pixels, bounded by the viewport.
            pub fn width(mut self, width: u16) -> Self {
                self.0.width = f32::from(width.max(180));
                self
            }
            /// Choose whether to dismiss on backdrop clicks. Escape and Close stay available.
            pub fn light_dismiss(mut self, enabled: bool) -> Self {
                self.0.light_dismiss = enabled;
                self
            }
        }
        impl ParentElement for $name {
            fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
                self.0.children.extend(elements);
            }
        }
        impl RenderOnce for $name {
            fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
                self.0.render(w, cx)
            }
        }
    };
}
overlay!(
    Modal,
    None,
    480.,
    "A centered modal dialog with a scrollable body and a blocking backdrop."
);
overlay!(
    Drawer,
    Some(Side::Right),
    360.,
    "A full-height side panel with a scrollable body and a blocking backdrop."
);
impl Drawer {
    /// Attach the drawer to the left or right side, defaulting to right.
    pub fn side(mut self, side: Side) -> Self {
        self.0.side = Some(side);
        self
    }
}
