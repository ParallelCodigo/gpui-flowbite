//! Desktop surfaces. The application owns panel positions, commands and notifications.
use crate::{
    Appearance, Button, ButtonVariant, Clipboard, Combobox, ControlSize, Dropdown, Icon,
    InputField, Locale, Modal, Side, Theme, Tone,
    controls::{Handler, interactive},
    essentials::row,
};
use gpui::{
    AnyElement, App, Bounds, ElementId, FontWeight, MouseButton, MouseMoveEvent, MouseUpEvent,
    Pixels, Role, SharedString, Window, canvas, div, prelude::*, px, relative, rgb,
};
use std::{cell::Cell, rc::Rc};

/// Two horizontally resizable panes. Changes are reported as a fraction in 0.1..=0.9.
#[derive(IntoElement)]
pub struct SplitPane {
    id: ElementId,
    ratio: f32,
    first: AnyElement,
    second: AnyElement,
    change: Option<Handler<f32>>,
}
fn clamp_ratio(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.1, 0.9)
    } else {
        0.5
    }
}
impl SplitPane {
    /// Supply a stable ID, fraction of available width and both panels.
    pub fn new(
        id: impl Into<ElementId>,
        ratio: f32,
        first: impl IntoElement,
        second: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            ratio: clamp_ratio(ratio),
            first: first.into_any_element(),
            second: second.into_any_element(),
            change: None,
        }
    }
    /// Receive drag and keyboard changes. Set the fraction and notify the parent.
    pub fn on_change(mut self, f: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
#[derive(Default)]
struct Drag {
    active: Cell<bool>,
    bounds: Cell<Bounds<Pixels>>,
}
impl RenderOnce for SplitPane {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let ratio = self.ratio;
        let drag = w
            .use_keyed_state((self.id.clone(), "split"), cx, |_, _| Rc::<Drag>::default())
            .read(cx)
            .clone();
        let mut splitter = div()
            .id("splitter")
            .role(Role::Splitter)
            .aria_label(Locale::text(cx, "Resize"))
            .aria_min_numeric_value(10.)
            .aria_max_numeric_value(90.)
            .aria_numeric_value(f64::from(ratio) * 100.)
            .w(px(8.))
            .flex_none()
            .bg(rgb(t.border))
            .rounded(px(3.));
        let mut container = div().id(self.id).flex().w_full().relative().min_w_0();
        if let Some(f) = self.change {
            let press = drag.clone();
            let key = f.clone();
            splitter = interactive(splitter, &t)
                .cursor(gpui::CursorStyle::ResizeLeftRight)
                .hover(|e| e.bg(rgb(t.primary.solid)))
                .on_mouse_down(MouseButton::Left, move |_, _, _| press.active.set(true))
                .on_key_down(move |ev, w, cx| {
                    let next = match ev.keystroke.key.as_str() {
                        "left" => ratio - 0.05,
                        "right" => ratio + 0.05,
                        "home" => 0.1,
                        "end" => 0.9,
                        _ => return,
                    };
                    cx.stop_propagation();
                    key(&clamp_ratio(next), w, cx);
                });
            container = container.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, w, _| {
                        drag.bounds.set(bounds);
                        let moved = drag.clone();
                        w.on_mouse_event(move |ev: &MouseMoveEvent, phase, w, cx| {
                            if phase.bubble() && moved.active.get() {
                                if !ev.dragging() {
                                    moved.active.set(false);
                                    return;
                                }
                                let b = moved.bounds.get();
                                let r = f32::from(ev.position.x - b.left())
                                    / f32::from(b.size.width).max(1.);
                                f(&clamp_ratio(r), w, cx);
                            }
                        });
                        w.on_mouse_event(move |_: &MouseUpEvent, _, _, _| drag.active.set(false));
                    },
                )
                .absolute()
                .inset_0(),
            );
        }
        container
            .child(
                div()
                    .min_w_0()
                    .w(relative(ratio))
                    .overflow_hidden()
                    .child(self.first),
            )
            .child(splitter)
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .overflow_hidden()
                    .child(self.second),
            )
    }
}

/// Place an optional tool panel at the left or right of a document.
#[derive(IntoElement)]
pub struct DockPanel {
    id: ElementId,
    side: Side,
    width: f32,
    visible: bool,
    panel: AnyElement,
    content: AnyElement,
}
impl DockPanel {
    /// Supply the panel and main document. The initial panel is 240 pixels wide.
    pub fn new(
        id: impl Into<ElementId>,
        side: Side,
        panel: impl IntoElement,
        content: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            side,
            panel: panel.into_any_element(),
            content: content.into_any_element(),
            width: 240.,
            visible: true,
        }
    }
    /// Set the preferred tool panel width. The panel may use up to 70% of its parent.
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(1.);
        self
    }
    /// Hide the panel and give all available space to the document.
    pub fn visible(mut self, show: bool) -> Self {
        self.visible = show;
        self
    }
}
impl RenderOnce for DockPanel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        div()
            .id(self.id)
            .flex()
            .w_full()
            .min_w_0()
            .when(self.side == Side::Right, |e| e.flex_row_reverse())
            .when(self.visible, |e| {
                e.child(
                    div()
                        .w(px(self.width))
                        .max_w(relative(0.7))
                        .flex_none()
                        .min_w_0()
                        .overflow_hidden()
                        .bg(rgb(t.raised))
                        .p(px(8.))
                        .child(self.panel),
                )
            })
            .child(div().flex_1().min_w_0().child(self.content))
    }
}

macro_rules! bar {
    ($name:ident,$role:ident,$doc:literal,$status:expr) => {
        #[doc=$doc]
        #[derive(IntoElement)]
        pub struct $name {
            id: ElementId,
            label: SharedString,
            children: Vec<AnyElement>,
        }
        impl $name {
            /// Supply a stable ID and accessible name, then append children with the GPUI builder.
            pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
                Self {
                    id: id.into(),
                    label: label.into(),
                    children: vec![],
                }
            }
        }
        impl ParentElement for $name {
            fn extend(&mut self, items: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(items)
            }
        }
        impl RenderOnce for $name {
            fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
                let style = Appearance::current(cx);
                let t = style.theme(cx);
                row(cx)
                    .id(self.id)
                    .role(Role::$role)
                    .aria_label(self.label)
                    .w_full()
                    .flex_wrap()
                    .bg(rgb(t.raised))
                    .p(px(style.gap.into()))
                    .text_color(rgb(t.text))
                    .when($status, |e| {
                        e.justify_between()
                            .text_size(px(12.))
                            .text_color(rgb(t.muted))
                            .border_t_1()
                            .border_color(rgb(t.border))
                    })
                    .children(self.children)
            }
        }
    };
}
bar!(
    Toolbar,
    Toolbar,
    "A wrapping strip of app actions and separators.",
    false
);
bar!(
    StatusBar,
    Status,
    "A compact status region for progress, counts and connection state.",
    true
);
bar!(
    MenuBar,
    MenuBar,
    "A row of named command menus with keyboard-accessible triggers.",
    false
);
impl MenuBar {
    /// Add a top-level command menu. The listener receives the index within this menu.
    pub fn menu(
        self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
        f: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.child(Dropdown::new(id, label, items).on_select(f))
    }
}

/// A collection of named property editors. Rows accept arbitrary GPUI controls.
#[derive(IntoElement)]
pub struct PropertyGrid {
    id: ElementId,
    rows: Vec<(SharedString, AnyElement)>,
}
impl PropertyGrid {
    /// Create an empty inspector.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            rows: vec![],
        }
    }
    /// Append a name and a value, toggle, select or another editable element.
    pub fn property(mut self, name: impl Into<SharedString>, editor: impl IntoElement) -> Self {
        self.rows.push((name.into(), editor.into_any_element()));
        self
    }
    /// Append a controlled single-line text property.
    pub fn text(
        self,
        id: impl Into<ElementId>,
        name: impl Into<SharedString>,
        value: impl Into<SharedString>,
        f: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        let name = name.into();
        self.property(name.clone(), InputField::new(id, name, value).on_change(f))
    }
}
impl RenderOnce for PropertyGrid {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let mut grid = div()
            .id(self.id)
            .role(Role::Grid)
            .aria_column_count(2)
            .aria_row_count(self.rows.len())
            .w_full()
            .flex()
            .flex_col()
            .text_color(rgb(t.text));
        for (i, (label, editor)) in self.rows.into_iter().enumerate() {
            grid = grid.child(
                row(cx)
                    .id(("property", i))
                    .role(Role::Row)
                    .border_b_1()
                    .border_color(rgb(t.border))
                    .py(px(6.))
                    .child(
                        div()
                            .id("key")
                            .role(Role::Cell)
                            .w(relative(0.34))
                            .text_color(rgb(t.muted))
                            .child(label),
                    )
                    .child(
                        div()
                            .id("value")
                            .role(Role::Cell)
                            .min_w_0()
                            .flex_1()
                            .child(editor),
                    ),
            );
        }
        grid
    }
}

/// A modal search palette. Mount it while open. The host closes it on selection or dismissal.
#[derive(IntoElement)]
pub struct CommandPalette {
    id: ElementId,
    commands: Vec<SharedString>,
    select: Handler<usize>,
    dismiss: Handler<()>,
}
impl CommandPalette {
    /// Actions are identified by their original indices, even while filtered.
    pub fn new(
        id: impl Into<ElementId>,
        commands: impl IntoIterator<Item = impl Into<SharedString>>,
        on_select: impl Fn(&usize, &mut Window, &mut App) + 'static,
        on_dismiss: impl Fn(&(), &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            commands: commands.into_iter().map(Into::into).collect(),
            select: Rc::new(on_select),
            dismiss: Rc::new(on_dismiss),
        }
    }
}
impl RenderOnce for CommandPalette {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let query = w.use_keyed_state((self.id.clone(), "command-query"), cx, |_, _| {
            SharedString::default()
        });
        let field = Combobox::new(
            "filter",
            Locale::text(cx, "Search"),
            query.read(cx).clone(),
            self.commands,
        )
        .persistent()
        .on_change(move |s, _, cx| {
            query.update(cx, |q, cx| {
                *q = s.clone();
                cx.notify();
            })
        })
        .on_select(move |i, w, cx| (self.select)(i, w, cx));
        Modal::new(self.id, Locale::text(cx, "Commands"), move |v, w, cx| {
            (self.dismiss)(v, w, cx)
        })
        .child(field)
    }
}

/// An application-owned notification. Stable IDs keep dismissal independent of ordering.
#[derive(Clone, Debug)]
pub struct Notice {
    /// Application identifier.
    pub id: usize,
    /// Message shown in the notification center.
    pub message: SharedString,
    /// Semantic color.
    pub tone: Tone,
}
impl Notice {
    /// Create a notice with an application ID, text and intent.
    pub fn new(id: usize, message: impl Into<SharedString>, tone: Tone) -> Self {
        Self {
            id,
            message: message.into(),
            tone,
        }
    }
}
/// A notification feed with individual dismissal and optional batch clearing.
#[derive(IntoElement)]
pub struct NotificationCenter {
    id: ElementId,
    notices: Vec<Notice>,
    dismiss: Option<Handler<usize>>,
    clear: Option<Handler<()>>,
}
impl NotificationCenter {
    /// Present notices in the order supplied.
    pub fn new(id: impl Into<ElementId>, notices: impl IntoIterator<Item = Notice>) -> Self {
        Self {
            id: id.into(),
            notices: notices.into_iter().collect(),
            dismiss: None,
            clear: None,
        }
    }
    /// Receive the stable ID of the dismissed item.
    pub fn on_dismiss(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.dismiss = Some(Rc::new(f));
        self
    }
    /// Show a Clear all command for a nonempty feed.
    pub fn on_clear(mut self, f: impl Fn(&(), &mut Window, &mut App) + 'static) -> Self {
        self.clear = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for NotificationCenter {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let name = Locale::text(cx, "Notifications");
        let header = row(cx)
            .justify_between()
            .child(Icon::Bell.svg(16.).text_color(rgb(t.text)))
            .child(format!("{} ({})", name, self.notices.len()))
            .when_some(self.clear.filter(|_| !self.notices.is_empty()), |e, f| {
                e.child(
                    Button::new("clear", Locale::text(cx, "Clear all"))
                        .variant(ButtonVariant::Ghost)
                        .size(ControlSize::Small)
                        .on_click(move |_, w, cx| f(&(), w, cx)),
                )
            });
        let mut feed = div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(name)
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(header)
            .when(self.notices.is_empty(), |e| {
                e.child(Locale::text(cx, "No notifications"))
            });
        for Notice { id, message, tone } in self.notices {
            let c = t.swatch(tone);
            feed = feed.child(
                row(cx)
                    .id(("notice", id))
                    .role(Role::Status)
                    .p(px(8.))
                    .rounded(px(6.))
                    .bg(rgb(c.soft))
                    .text_color(rgb(c.text))
                    .child(div().flex_1().child(message))
                    .when_some(self.dismiss.clone(), |e, f| {
                        e.child(
                            Button::icon_only("dismiss", Locale::text(cx, "Dismiss"), Icon::Close)
                                .variant(ButtonVariant::Ghost)
                                .size(ControlSize::Small)
                                .tone(tone)
                                .on_click(move |_, w, cx| f(&id, w, cx)),
                        )
                    }),
            );
        }
        feed
    }
}

/// A read-only, monospaced source listing with a copy button and optional line numbers.
#[derive(IntoElement)]
pub struct CodeBlock {
    id: ElementId,
    source: SharedString,
    language: Option<SharedString>,
    numbers: bool,
}
impl CodeBlock {
    /// Store the exact source used for copying.
    pub fn new(id: impl Into<ElementId>, source: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            source: source.into(),
            language: None,
            numbers: false,
        }
    }
    /// Show a language label above the listing.
    pub fn language(mut self, name: impl Into<SharedString>) -> Self {
        self.language = Some(name.into());
        self
    }
    /// Decorate each displayed line with a number, without changing clipboard text.
    pub fn line_numbers(mut self, show: bool) -> Self {
        self.numbers = show;
        self
    }
}
impl RenderOnce for CodeBlock {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let label = self.language.unwrap_or_else(|| Locale::text(cx, "Code"));
        let source = if self.numbers {
            self.source
                .split('\n')
                .enumerate()
                .map(|(i, s)| format!("{:>4}  {s}", i + 1))
                .collect::<Vec<_>>()
                .join("\n")
                .into()
        } else {
            self.source.clone()
        };
        div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(label.clone())
            .bg(rgb(t.raised))
            .rounded(px(8.))
            .p(px(10.))
            .min_w_0()
            .child(
                row(cx)
                    .justify_between()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(label)
                    .child(Clipboard::new("copy", self.source).label(Locale::text(cx, "Copy"))),
            )
            .child(
                div()
                    .id("source")
                    .role(Role::Code)
                    .overflow_x_scroll()
                    .py(px(6.))
                    .font_family("monospace")
                    .text_color(rgb(t.text))
                    .whitespace_nowrap()
                    .child(source),
            )
    }
}
