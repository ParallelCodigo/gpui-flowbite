//! Live messages and determinate and indeterminate progress indicators.
use crate::{
    Icon, Theme, Tone,
    controls::{Handler, interactive},
};
use gpui::{
    App, ClickEvent, ElementId, FontWeight, Role, SharedString, Svg, TimedTransformation,
    Transformation, Window, div, prelude::*, px, relative, rgb,
};
use std::rc::Rc;
use std::time::Duration;

pub(crate) fn ring(size: f32) -> Svg {
    Icon::Ring
        .svg(size)
        .with_timed_transformation(TimedTransformation::rotation(
            Duration::from_millis(850),
            Transformation::default(),
        ))
}

/// An indeterminate activity indicator with a motion-free option.
#[derive(IntoElement)]
#[must_use]
pub struct Spinner {
    id: ElementId,
    label: SharedString,
    tone: Tone,
    diameter: f32,
    animated: bool,
}

impl Spinner {
    /// Provide a stable ID and accessible description of the pending task.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            tone: Tone::Primary,
            diameter: 24.,
            animated: true,
        }
    }
    /// Set the color of the rotating arc.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Provide a diameter in logical pixels, with a minimum of eight.
    pub fn diameter(mut self, pixels: u16) -> Self {
        self.diameter = pixels.clamp(8, 256).into();
        self
    }
    /// Turn off rotation, for example to respect a reduced-motion setting.
    pub fn animated(mut self, enabled: bool) -> Self {
        self.animated = enabled;
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).swatch(self.tone);
        let icon = if self.animated {
            ring(self.diameter)
        } else {
            Icon::Ring.svg(self.diameter)
        };
        div()
            .id(self.id)
            .role(Role::ProgressIndicator)
            .aria_label(self.label)
            .size(px(self.diameter))
            .flex_none()
            .child(icon.text_color(rgb(c.solid)))
    }
}

/// A controlled progress bar expressed in percent.
#[derive(IntoElement)]
#[must_use]
pub struct Progress {
    id: ElementId,
    label: SharedString,
    percent: f32,
    tone: Tone,
    show_label: bool,
}

impl Progress {
    /// Clamp a percentage to 0–100. NaN and negative infinity produce an empty bar.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, percent: f32) -> Self {
        let percent = if percent.is_nan() {
            0.
        } else {
            percent.clamp(0., 100.)
        };
        Self {
            id: id.into(),
            label: label.into(),
            percent,
            tone: Tone::Primary,
            show_label: true,
        }
    }
    /// Return the value used by both the fill and the accessibility node.
    pub fn percent(&self) -> f32 {
        self.percent
    }
    /// Set the fill color.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Toggle the visible label and percentage. The accessible label is always present.
    pub fn show_label(mut self, show: bool) -> Self {
        self.show_label = show;
        self
    }
}
impl RenderOnce for Progress {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let value = format!("{:.0}%", self.percent);
        div()
            .id(self.id)
            .role(Role::ProgressIndicator)
            .aria_label(self.label.clone())
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(100.)
            .aria_numeric_value(self.percent.into())
            .aria_value(value.clone())
            .flex()
            .flex_col()
            .w_full()
            .gap(px(8.))
            .when(self.show_label, |el| {
                el.child(
                    div()
                        .flex()
                        .justify_between()
                        .items_center()
                        .text_size(px(14.))
                        .text_color(rgb(t.text))
                        .font_weight(FontWeight::MEDIUM)
                        .child(self.label)
                        .child(
                            div()
                                .text_size(px(13.))
                                .text_color(rgb(t.muted))
                                .child(value),
                        ),
                )
            })
            .child(
                div()
                    .w_full()
                    .h(px(8.))
                    .rounded_full()
                    .bg(rgb(t.border))
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .w(relative(self.percent / 100.))
                            .rounded_full()
                            .bg(rgb(t.swatch(self.tone).solid)),
                    ),
            )
    }
}

/// An inline status message. Applications decide when to remove dismissed alerts.
#[derive(IntoElement)]
#[must_use]
pub struct Alert {
    id: ElementId,
    message: SharedString,
    title: Option<SharedString>,
    tone: Tone,
    dismiss: Option<Handler<ClickEvent>>,
}
impl Alert {
    /// Create an informational alert.
    pub fn new(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            message: message.into(),
            title: None,
            tone: Tone::Primary,
            dismiss: None,
        }
    }
    /// Add a bold heading above the message.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
    /// Choose the semantic palette and matching status icon.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Add a focusable close button. The callback should hide the alert in your view.
    pub fn on_dismiss(
        mut self,
        callback: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.dismiss = Some(Rc::new(callback));
        self
    }
}
impl RenderOnce for Alert {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let c = theme.swatch(self.tone);
        let icon = match self.tone {
            Tone::Success => Icon::Confirm,
            Tone::Warning => Icon::Warning,
            Tone::Danger => Icon::Error,
            _ => Icon::Info,
        };
        let label = match &self.title {
            Some(title) => format!("{}. {}", title, self.message).into(),
            None => self.message.clone(),
        };
        div()
            .id(self.id)
            .role(Role::Alert)
            .aria_label(label)
            .w_full()
            .flex()
            .items_center()
            .gap(px(10.))
            .rounded(px(9.))
            .border_1()
            .border_color(rgb(c.border))
            .bg(rgb(c.soft))
            .text_color(rgb(c.text))
            .py(px(12.))
            .px(px(14.))
            .text_size(px(14.))
            .child(icon.svg(20.).text_color(rgb(c.text)))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .when_some(self.title, |el, title| {
                        el.child(div().font_weight(FontWeight::SEMIBOLD).child(title))
                    })
                    .child(self.message),
            )
            .when_some(self.dismiss, |el, f| {
                el.child(
                    interactive(
                        div()
                            .id("close")
                            .role(Role::Button)
                            .aria_label(crate::Locale::text(cx, "Dismiss alert")),
                        &theme,
                    )
                    .flex()
                    .flex_none()
                    .size(px(26.))
                    .items_center()
                    .justify_center()
                    .rounded(px(6.))
                    .hover(|s| s.bg(rgb(c.border)))
                    .child(Icon::Close.svg(16.).text_color(rgb(c.text)))
                    .on_click(move |e, w, cx| f(e, w, cx)),
                )
            })
    }
}
