//! Composable banners, messages, device frames, grids and status labels.
use crate::{Button, ButtonVariant, ControlSize, Icon, Theme, Tone, controls::Handler};
use gpui::{
    AnyElement, App, ClickEvent, ClipboardItem, ElementId, FontWeight, Role, SharedString, Window,
    div, prelude::*, px, rgb,
};
use std::rc::Rc;

macro_rules! container {
    ($($name:ident),+) => {$(
        impl ParentElement for $name {
            fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
                self.children.extend(children);
            }
        }
    )+};
}
container!(Banner, Footer, Jumbotron, DeviceMockup, ChatBubble, Gallery);

/// A full-width announcement with optional actions and a dismiss button.
#[derive(IntoElement)]
pub struct Banner {
    id: ElementId,
    message: SharedString,
    tone: Tone,
    dismiss: Option<Handler<ClickEvent>>,
    children: Vec<AnyElement>,
}
impl Banner {
    /// Create an announcement. Add action elements with `.child(...)`.
    pub fn new(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            message: message.into(),
            tone: Tone::Primary,
            dismiss: None,
            children: vec![],
        }
    }
    /// Set the announcement palette.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Ask the host to remove this banner when the close button is activated.
    pub fn on_dismiss(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.dismiss = Some(Rc::new(f));
        self
    }
}

fn close_button(handler: Handler<ClickEvent>, cx: &App) -> Button {
    Button::icon_only("dismiss", crate::Locale::text(cx, "Dismiss"), Icon::Close)
        .variant(ButtonVariant::Ghost)
        .tone(Tone::Neutral)
        .size(ControlSize::Small)
        .on_click(move |e, w, cx| handler(e, w, cx))
}
impl RenderOnce for Banner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).swatch(self.tone);
        div()
            .id(self.id)
            .role(Role::Banner)
            .aria_label(self.message.clone())
            .w_full()
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(18.))
            .py(px(10.))
            .text_size(px(14.))
            .border_b_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.soft))
            .text_color(rgb(c.text))
            .child(Icon::Info.svg(18.).text_color(rgb(c.text)))
            .child(div().flex_1().min_w_0().child(self.message))
            .children(self.children)
            .when_some(self.dismiss, |e, f| e.child(close_button(f, cx)))
    }
}

/// A transient notification. The host decides its placement and lifetime.
#[derive(IntoElement)]
pub struct Toast {
    id: ElementId,
    message: SharedString,
    tone: Tone,
    dismiss: Option<Handler<ClickEvent>>,
    action: Option<AnyElement>,
}
impl Toast {
    /// Create a status announcement. Use an outer absolute container to position it.
    pub fn new(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            message: message.into(),
            tone: Tone::Primary,
            dismiss: None,
            action: None,
        }
    }
    /// Choose colors and a matching status icon.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Add an action such as Undo.
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
    /// Show a close button and call the listener on activation.
    pub fn on_dismiss(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.dismiss = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Toast {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let c = t.swatch(self.tone);
        let icon = match self.tone {
            Tone::Success => Icon::Confirm,
            Tone::Warning => Icon::Warning,
            Tone::Danger => Icon::Error,
            _ => Icon::Info,
        };
        div()
            .id(self.id)
            .role(Role::Status)
            .aria_label(self.message.clone())
            .flex()
            .items_center()
            .gap(px(12.))
            .p(px(12.))
            .max_w(px(430.))
            .rounded(px(12.))
            .text_size(px(14.))
            .bg(rgb(t.surface))
            .text_color(rgb(t.text))
            .shadow_md()
            .border_1()
            .border_color(rgb(t.border))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .size(px(32.))
                    .rounded(px(8.))
                    .bg(rgb(c.soft))
                    .text_color(rgb(c.text))
                    .child(icon.svg(19.).text_color(rgb(c.text))),
            )
            .child(div().min_w_0().child(self.message))
            .children(self.action)
            .when_some(self.dismiss, |e, f| e.child(close_button(f, cx)))
    }
}

/// A compact status dot or counter. Wrap it in an absolute container to overlay an avatar.
#[derive(IntoElement)]
pub struct Indicator {
    label: SharedString,
    tone: Tone,
    count: Option<usize>,
    id: ElementId,
}
impl Indicator {
    /// Give the dot an accessible description such as "Online".
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            tone: Tone::Success,
            count: None,
        }
    }
    /// Set the fill color.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Show a count. Visual counts are capped at 99+ while assistive tools receive the full number.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count);
        self
    }
}
impl RenderOnce for Indicator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).swatch(self.tone);
        let dot = div()
            .id(self.id)
            .role(Role::Status)
            .aria_label(self.label)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded_full()
            .text_color(rgb(c.on_solid))
            .bg(rgb(c.solid));
        match self.count {
            Some(n) => dot
                .min_w(px(20.))
                .h(px(20.))
                .px(px(5.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(11.))
                .aria_value(n.to_string())
                .child(if n > 99 { "99+".into() } else { n.to_string() }),
            None => dot.size(px(10.)),
        }
    }
}

/// Inline copy action that writes the supplied text to the system clipboard on activation.
#[derive(IntoElement)]
pub struct Clipboard {
    id: ElementId,
    text: SharedString,
    label: Option<SharedString>,
    copied: Option<Handler<ClickEvent>>,
}
impl Clipboard {
    /// The text is kept in memory until the button is activated or dropped.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            label: None,
            copied: None,
        }
    }
    /// Change the button label.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// Run a callback after submitting the clipboard write, for example to show a toast.
    pub fn on_copy(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.copied = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Clipboard {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        Button::new(
            self.id,
            self.label
                .unwrap_or_else(|| crate::Locale::text(cx, "Copy")),
        )
        .size(ControlSize::Small)
        .variant(ButtonVariant::Soft)
        .icon(Icon::Copy)
        .on_click(move |e, w, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(self.text.to_string()));
            if let Some(f) = &self.copied {
                f(e, w, cx);
            }
        })
    }
}

/// A message with a sender, optional timestamp, and space for attachments.
#[derive(IntoElement)]
pub struct ChatBubble {
    sender: SharedString,
    text: SharedString,
    time: Option<SharedString>,
    outgoing: bool,
    children: Vec<AnyElement>,
}
impl ChatBubble {
    /// Create an incoming message.
    pub fn new(sender: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            sender: sender.into(),
            text: text.into(),
            time: None,
            outgoing: false,
            children: vec![],
        }
    }
    /// Align outgoing messages to the right and apply the primary accent.
    pub fn outgoing(mut self, outgoing: bool) -> Self {
        self.outgoing = outgoing;
        self
    }
    /// Add a host-formatted timestamp or delivery status.
    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = Some(time.into());
        self
    }
}
impl RenderOnce for ChatBubble {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let c = if self.outgoing { t.primary } else { t.neutral };
        div()
            .w_full()
            .flex()
            .when(self.outgoing, |e| e.justify_end())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .max_w(gpui::relative(0.85))
                    .gap(px(6.))
                    .px(px(15.))
                    .py(px(11.))
                    .rounded(px(16.))
                    .when(self.outgoing, |e| e.rounded_tr(px(3.)))
                    .when(!self.outgoing, |e| e.rounded_tl(px(3.)))
                    .bg(rgb(c.soft))
                    .text_color(rgb(t.text))
                    .text_size(px(14.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(10.))
                            .text_size(px(12.))
                            .child(
                                div()
                                    .text_color(rgb(c.text))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(self.sender),
                            )
                            .when_some(self.time, |e, time| {
                                e.child(div().text_color(rgb(t.muted)).child(time))
                            }),
                    )
                    .child(self.text)
                    .children(self.children),
            )
    }
}

/// A responsive footer with a caption and trailing links or controls.
#[derive(IntoElement)]
pub struct Footer {
    caption: SharedString,
    children: Vec<AnyElement>,
}
impl Footer {
    /// Add links with `.child(...)`.
    pub fn new(caption: impl Into<SharedString>) -> Self {
        Self {
            caption: caption.into(),
            children: vec![],
        }
    }
}
impl RenderOnce for Footer {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        div()
            .w_full()
            .flex()
            .flex_wrap()
            .justify_between()
            .items_center()
            .gap(px(12.))
            .py(px(16.))
            .border_t_1()
            .border_color(rgb(t.border))
            .text_color(rgb(t.muted))
            .text_size(px(13.))
            .child(self.caption)
            .child(
                div()
                    .flex()
                    .items_center()
                    .flex_wrap()
                    .gap(px(12.))
                    .children(self.children),
            )
    }
}

/// A centered hero section with a heading, a summary and optional actions.
#[derive(IntoElement)]
pub struct Jumbotron {
    title: SharedString,
    summary: SharedString,
    children: Vec<AnyElement>,
}
impl Jumbotron {
    /// Place calls to action below the summary with `.child(...)`.
    pub fn new(title: impl Into<SharedString>, summary: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            summary: summary.into(),
            children: vec![],
        }
    }
}
impl RenderOnce for Jumbotron {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        div()
            .w_full()
            .rounded(px(16.))
            .p(px(32.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(14.))
            .text_center()
            .bg(rgb(t.primary.soft))
            .text_color(rgb(t.text))
            .child(
                div()
                    .text_size(px(30.))
                    .font_weight(FontWeight::BOLD)
                    .child(self.title),
            )
            .child(
                div()
                    .max_w(px(640.))
                    .text_size(px(16.))
                    .text_color(rgb(t.muted))
                    .child(self.summary),
            )
            .when(!self.children.is_empty(), |e| {
                e.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .justify_center()
                        .gap(px(12.))
                        .children(self.children),
                )
            })
    }
}

/// A fixed-column media grid. Accepts images, captions, buttons or custom elements.
#[derive(IntoElement)]
pub struct Gallery {
    cols: u16,
    gap: f32,
    children: Vec<AnyElement>,
}
impl Gallery {
    /// Create a grid with 1 to 24 columns.
    pub fn new(columns: u16) -> Self {
        Self {
            cols: columns.clamp(1, 24),
            gap: 12.,
            children: vec![],
        }
    }
    /// Set cell spacing in logical pixels.
    pub fn gap(mut self, pixels: f32) -> Self {
        self.gap = pixels.max(0.);
        self
    }
}
impl RenderOnce for Gallery {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .grid()
            .grid_cols(self.cols)
            .gap(px(self.gap))
            .w_full()
            .children(self.children.into_iter().map(|item| {
                div()
                    .min_w_0()
                    .rounded(px(9.))
                    .overflow_hidden()
                    .child(item)
            }))
    }
}

/// Frame shape for [`DeviceMockup`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Device {
    /// A portrait phone with a camera cutout.
    Phone,
    /// A landscape tablet.
    Tablet,
    /// A laptop with a base.
    Laptop,
}

/// A decorative device bezel around ordinary interactive GPUI elements.
#[derive(IntoElement)]
pub struct DeviceMockup {
    device: Device,
    width: f32,
    children: Vec<AnyElement>,
}
impl DeviceMockup {
    /// Select the frame. Content is clipped to the inner screen.
    pub fn new(device: Device) -> Self {
        Self {
            device,
            width: if device == Device::Phone { 196. } else { 320. },
            children: vec![],
        }
    }
    /// Width of the bezel in logical pixels.
    pub fn width(mut self, width: u16) -> Self {
        self.width = f32::from(width.clamp(80, 2048));
        self
    }
}
impl RenderOnce for DeviceMockup {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let phone = self.device == Device::Phone;
        let ratio = match self.device {
            Device::Phone => 1.98,
            Device::Tablet => 0.74,
            Device::Laptop => 0.63,
        };
        let radius = if phone { 24. } else { 12. };
        div()
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .w(px(self.width))
                    .h(px(self.width * ratio))
                    .bg(rgb(0x242b38))
                    .p(px(7.))
                    .rounded(px(radius))
                    .child(
                        div()
                            .size_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .overflow_hidden()
                            .rounded(px(radius - 6.))
                            .bg(rgb(Theme::current(cx).surface))
                            .when(phone, |e| {
                                e.child(
                                    div()
                                        .flex_none()
                                        .mt(px(5.))
                                        .w(px(self.width * 0.32))
                                        .h(px(8.))
                                        .rounded_full()
                                        .bg(rgb(0x171e2c)),
                                )
                            })
                            .child(div().flex_1().w_full().children(self.children)),
                    ),
            )
            .when(self.device == Device::Laptop, |e| {
                e.child(
                    div()
                        .w(px(self.width * 1.1))
                        .h(px(9.))
                        .bg(rgb(0x7c879b))
                        .rounded_b(px(7.)),
                )
            })
    }
}

/// A chronological list. Events keep the order supplied by the host.
#[derive(IntoElement, Default)]
pub struct Timeline {
    items: Vec<(SharedString, SharedString, AnyElement, Tone)>,
}
impl Timeline {
    /// Start with no events.
    pub fn new() -> Self {
        Self::default()
    }
    /// Append a timestamp, heading, rich body and marker color.
    pub fn event(
        mut self,
        time: impl Into<SharedString>,
        title: impl Into<SharedString>,
        body: impl IntoElement,
        tone: Tone,
    ) -> Self {
        self.items
            .push((time.into(), title.into(), body.into_any_element(), tone));
        self
    }
}
impl RenderOnce for Timeline {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let n = self.items.len();
        div()
            .flex()
            .flex_col()
            .w_full()
            .children(self.items.into_iter().enumerate().map(
                move |(i, (time, title, body, tone))| {
                    div()
                        .flex()
                        .gap(px(14.))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .items_center()
                                .child(
                                    div()
                                        .mt(px(4.))
                                        .size(px(11.))
                                        .rounded_full()
                                        .bg(rgb(t.swatch(tone).solid)),
                                )
                                .when(i + 1 < n, |e| {
                                    e.child(div().flex_1().w(px(2.)).bg(rgb(t.border)))
                                }),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_1()
                                .flex_col()
                                .gap(px(4.))
                                .when(i + 1 < n, |e| e.pb(px(20.)))
                                .text_size(px(14.))
                                .text_color(rgb(t.muted))
                                .child(div().text_size(px(12.)).child(time))
                                .child(
                                    div()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(t.text))
                                        .child(title),
                                )
                                .child(body),
                        )
                },
            ))
    }
}
