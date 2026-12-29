//! Text controls share one editor and the platform input method.
mod editor;

use crate::{Button, ButtonVariant, ControlSize, Icon, Select, Theme, controls::Handler};
use editor::Editor;
use gpui::{
    App, CursorStyle, ElementId, ElementInputHandler, MouseButton, MouseMoveEvent, Role,
    SharedString, Window, canvas, div, prelude::*, px, rgb,
};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Text,
    Search,
    Number,
    Phone,
    Floating,
    Multi,
}

impl Kind {
    fn role(self) -> Role {
        match self {
            Self::Text | Self::Floating => Role::TextInput,
            Self::Search => Role::SearchInput,
            Self::Number => Role::NumberInput,
            Self::Phone => Role::PhoneNumberInput,
            Self::Multi => Role::MultilineTextInput,
        }
    }
}

#[derive(Clone, Copy)]
struct Numeric {
    min: f64,
    max: f64,
    step: f64,
}

struct Field {
    id: ElementId,
    label: SharedString,
    value: SharedString,
    placeholder: SharedString,
    error: Option<SharedString>,
    kind: Kind,
    rows: u8,
    disabled: bool,
    number: Numeric,
    codes: Option<Select>,
    change: Option<Handler<SharedString>>,
    submit: Option<Handler<SharedString>>,
}

macro_rules! field {
    ($name:ident, $kind:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(IntoElement)]
        #[must_use]
        pub struct $name(Field);
        impl $name {
            /// Set a stable ID, accessible label and current text. Keep the text in
            /// the parent view and apply changes received from `on_change`.
            pub fn new(
                id: impl Into<ElementId>,
                label: impl Into<SharedString>,
                value: impl Into<SharedString>,
            ) -> Self {
                Self(Field {
                    id: id.into(),
                    label: label.into(),
                    value: value.into(),
                    kind: Kind::$kind,
                    placeholder: SharedString::default(),
                    error: None,
                    disabled: false,
                    number: Numeric {
                        min: f64::MIN,
                        max: f64::MAX,
                        step: 1.,
                    },
                    rows: 4,
                    change: None,
                    submit: None,
                    codes: None,
                })
            }
            /// Hint shown while the field is empty.
            pub fn placeholder(mut self, hint: impl Into<SharedString>) -> Self {
                self.0.placeholder = hint.into();
                self
            }
            /// Mark the input invalid and show this message under it.
            pub fn error(mut self, message: impl Into<SharedString>) -> Self {
                self.0.error = Some(message.into());
                self
            }
            /// Suppress edits, keyboard focus and embedded buttons.
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.0.disabled = disabled;
                self
            }
            /// Receive each proposed replacement, including intermediate composition text.
            pub fn on_change(
                mut self,
                callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.0.change = Some(Rc::new(callback));
                self
            }
            /// Handle Enter, or Ctrl/Cmd+Enter in a multiline field.
            pub fn on_submit(
                mut self,
                callback: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.0.submit = Some(Rc::new(callback));
                self
            }
        }
        impl RenderOnce for $name {
            fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
                self.0.render(w, cx)
            }
        }
    };
}
field!(
    InputField,
    Text,
    "Single-line text input with a persistent label and optional validation message."
);
field!(
    SearchInput,
    Search,
    "Single-line search with a submit icon and a clear button."
);
field!(
    PhoneInput,
    Phone,
    "Phone number input supporting digits, spaces, plus, parentheses, periods and hyphens. Dial codes are separate from the local number."
);
field!(
    NumberInput,
    Number,
    "Decimal text editor with increment and decrement buttons. Values are strings to preserve partial edits such as a minus sign or a trailing point."
);
field!(
    FloatingLabel,
    Floating,
    "Text field whose label moves to the border on focus or when filled."
);
field!(
    Textarea,
    Multi,
    "Multiline editor with wrapping, scrolling and newline insertion."
);

impl Textarea {
    /// Set the visible line count, clamped to 1 through 64. Text length is unrestricted.
    pub fn rows(mut self, rows: u8) -> Self {
        self.0.rows = rows.clamp(1, 64);
        self
    }
}
impl NumberInput {
    /// Clamp the step buttons, arrow keys and committed values to this finite interval.
    /// Incomplete edits are allowed until the user submits or leaves the field.
    pub fn limits(mut self, min: f64, max: f64) -> Self {
        if min.is_finite() && max.is_finite() && min <= max {
            self.0.number.min = min;
            self.0.number.max = max;
        }
        self
    }
    /// Step by a positive, finite amount. Invalid values are ignored.
    pub fn step(mut self, step: f64) -> Self {
        if step > 0. && step.is_finite() {
            self.0.number.step = step;
        }
        self
    }
}
impl PhoneInput {
    /// Display a separate calling-code selector. The callback receives the chosen index.
    pub fn dial_codes<I, S>(
        mut self,
        codes: I,
        selected: usize,
        on_select: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        self.0.codes = Some(
            Select::new("dial-code", "Code", codes)
                .selected(Some(selected))
                .on_select(on_select),
        );
        self
    }
}

impl Field {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let editor = w.use_keyed_state((self.id.clone(), "editor"), cx, |w, cx| {
            Editor::new(&self, w, cx)
        });
        let focus = editor.update(cx, |ed, _| ed.sync(&self));
        let disabled = self.disabled;
        let focused = !disabled && focus.is_focused(w);
        let floating = self.kind == Kind::Floating;
        let lifted = focused || !self.value.is_empty();
        let multiple = self.kind == Kind::Multi;
        let rows = if multiple { self.rows } else { 1 };
        let border = if self.error.is_some() {
            t.danger.solid
        } else if focused {
            t.primary.solid
        } else {
            t.border
        };
        let label_color = if self.error.is_some() {
            t.danger.text
        } else if focused {
            t.primary.text
        } else {
            t.muted
        };
        let mut input = div()
            .id("text")
            .flex_1()
            .min_w_0()
            .py(px(9.))
            .overflow_hidden()
            .role(self.kind.role())
            .aria_label(self.label.clone())
            .aria_value(self.value.clone())
            .aria_placeholder(self.placeholder.clone())
            .when_some(self.error.clone(), |d, e| d.aria_description(e))
            .child(
                canvas(|_, _, _| (), {
                    let editor = editor.clone();
                    let focus = focus.clone();
                    move |bounds, _, w, cx| {
                        if !disabled {
                            w.handle_input(
                                &focus,
                                ElementInputHandler::new(bounds, editor.clone()),
                                cx,
                            );
                        }
                        // Continue a selection after the pointer leaves the field's hitbox.
                        if !disabled && focused {
                            let drag = editor.clone();
                            w.on_mouse_event(move |ev: &MouseMoveEvent, phase, w, cx| {
                                if phase.bubble() && ev.dragging() && drag.read(cx).dragging {
                                    drag.update(cx, |e, cx| e.drag(ev.position, w, cx));
                                }
                            });
                        }
                        editor.update(cx, |ed, cx| ed.paint(bounds, w, cx));
                    }
                })
                .w_full()
                .h(px(22. * f32::from(rows))),
            );
        if !disabled {
            input = input
                .track_focus(&focus)
                .cursor(CursorStyle::IBeam)
                .on_key_down({
                    let ed = editor.clone();
                    move |ev, w, cx| ed.update(cx, |e, cx| e.key(ev, w, cx))
                })
                .on_mouse_down(MouseButton::Left, {
                    let ed = editor.clone();
                    move |ev, w, cx| {
                        w.focus(&focus, cx);
                        w.request_virtual_keyboard();
                        ed.update(cx, |e, cx| e.press(ev, w, cx));
                    }
                })
                .on_mouse_up(MouseButton::Left, {
                    let ed = editor.clone();
                    move |_, _, cx| ed.update(cx, |e, _| e.dragging = false)
                })
                .on_mouse_up_out(MouseButton::Left, {
                    let ed = editor.clone();
                    move |_, _, cx| ed.update(cx, |e, _| e.dragging = false)
                });
            if multiple {
                let ed = editor.clone();
                input = input.on_scroll(move |ev, _, cx| {
                    ed.update(cx, |e, cx| e.scroll(ev.delta.pixel_delta(px(22.)).y, cx))
                });
            }
        }
        let action = |id, label, icon| {
            Button::icon_only(id, label, icon)
                .size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .disabled(disabled)
        };
        let mut box_el = div()
            .relative()
            .flex()
            .flex_1()
            .min_w_0()
            .items_center()
            .gap(px(6.))
            .px(px(10.))
            .rounded(px(8.))
            .border_1()
            .border_color(rgb(border))
            .bg(rgb(t.surface))
            .text_color(rgb(t.muted));
        if self.kind == Kind::Search {
            let ed = editor.clone();
            if self.submit.is_some() {
                box_el = box_el.child(
                    action("search", "Search", Icon::Search)
                        .on_click(move |_, w, cx| ed.update(cx, |e, cx| e.submit(w, cx))),
                );
            } else {
                box_el = box_el.child(Icon::Search.svg(18.));
            }
        }
        if self.kind == Kind::Number {
            let ed = editor.clone();
            box_el = box_el.child(
                action("less", "Decrease", Icon::Minus)
                    .disabled(disabled || self.change.is_none())
                    .on_click(move |_, w, cx| ed.update(cx, |e, cx| e.step(-1., w, cx))),
            );
        }
        box_el = box_el.child(input);
        if self.kind == Kind::Number {
            let ed = editor.clone();
            box_el = box_el.child(
                action("more", "Increase", Icon::Plus)
                    .disabled(disabled || self.change.is_none())
                    .on_click(move |_, w, cx| ed.update(cx, |e, cx| e.step(1., w, cx))),
            );
        }
        if self.kind == Kind::Search && !self.value.is_empty() && self.change.is_some() {
            box_el = box_el.child(
                action("clear", "Clear search", Icon::Close)
                    .on_click(move |_, w, cx| editor.update(cx, |e, cx| e.clear(w, cx))),
            );
        }
        if floating && lifted {
            box_el = box_el.child(
                div()
                    .absolute()
                    .top(px(-10.))
                    .left(px(8.))
                    .px(px(4.))
                    .text_size(px(12.))
                    .bg(rgb(t.surface))
                    .text_color(rgb(label_color))
                    .child(self.label.clone()),
            );
        }
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .gap(px(6.))
            .min_w_0()
            .w_full()
            .text_size(px(14.))
            .text_color(rgb(t.text))
            .when(disabled, |d| d.opacity(0.5))
            .when(floating, |d| d.pt(px(10.)))
            .when(!floating, |d| d.child(self.label))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .min_w_0()
                    .when_some(self.codes, |d, codes| {
                        d.child(
                            div()
                                .w(px(112.))
                                .flex_none()
                                .child(codes.disabled(disabled)),
                        )
                    })
                    .child(box_el),
            )
            .when_some(self.error, |d, e| {
                d.child(
                    div()
                        .text_size(px(12.))
                        .text_color(rgb(t.danger.text))
                        .child(e),
                )
            })
    }
}
