//! File selection and numeric sliders.
use crate::{
    Button, ButtonVariant, Icon, Theme, Tone,
    controls::{Handler, interactive},
};
use gpui::{
    AccessibleAction, App, Bounds, ElementId, MouseButton, MouseMoveEvent, MouseUpEvent,
    PathPromptOptions, Pixels, Role, SharedString, Window, canvas, div, prelude::*, px, relative,
    rgb,
};
use std::{cell::Cell, path::PathBuf, rc::Rc};

/// Result of an asynchronous system file picker request.
#[derive(Clone, Debug)]
pub enum FileSelection {
    /// The local paths chosen by the user. No file is read or uploaded.
    Picked(Vec<PathBuf>),
    /// The dialog was cancelled.
    Cancelled,
    /// The system could not show or complete the dialog.
    Error(String),
}

/// A button backed by the operating system's file picker.
#[derive(IntoElement)]
pub struct FileInput {
    id: ElementId,
    label: SharedString,
    caption: Option<SharedString>,
    multiple: bool,
    disabled: bool,
    change: Option<Handler<FileSelection>>,
}
impl FileInput {
    /// Create a single-file input. Use `on_change` to receive the paths.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            caption: None,
            multiple: false,
            disabled: false,
            change: None,
        }
    }
    /// Allow a multi-file selection.
    pub fn multiple(mut self, enabled: bool) -> Self {
        self.multiple = enabled;
        self
    }
    /// Supply a display name or status from the host.
    pub fn caption(mut self, caption: impl Into<SharedString>) -> Self {
        self.caption = Some(caption.into());
        self
    }
    /// Disable the browse button.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Receive the selection, cancellation or error if the window is still open.
    pub fn on_change(
        mut self,
        f: impl Fn(&FileSelection, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for FileInput {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let button = Button::new(self.id, self.label.clone())
            .variant(ButtonVariant::Soft)
            .icon(Icon::Upload)
            .disabled(self.disabled || self.change.is_none())
            .on_click(move |_, w, cx| {
                let Some(callback) = self.change.clone() else {
                    return;
                };
                let picker = cx.prompt_for_paths(PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple: self.multiple,
                    prompt: Some(self.label.clone()),
                });
                w.spawn(cx, async move |cx| {
                    let selection = match picker.await {
                        Ok(Ok(Some(paths))) if !paths.is_empty() => FileSelection::Picked(paths),
                        Ok(Ok(_)) => FileSelection::Cancelled,
                        Ok(Err(error)) => FileSelection::Error(error.to_string()),
                        Err(error) => FileSelection::Error(error.to_string()),
                    };
                    let _ = cx.update(|w, cx| callback(&selection, w, cx));
                })
                .detach();
            });
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(button)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(px(13.))
                    .text_color(rgb(t.muted))
                    .child(
                        self.caption
                            .unwrap_or_else(|| crate::Locale::text(cx, "No file selected")),
                    ),
            )
    }
}

#[derive(Clone, Copy)]
struct Scale {
    start: f64,
    end: f64,
    step: f64,
}
impl Scale {
    fn snap(self, value: f64) -> f64 {
        if value.is_nan() || value <= self.start {
            return self.start;
        }
        if value >= self.end {
            return self.end;
        }
        let count = ((value - self.start) / self.step).round();
        (self.start + count * self.step).clamp(self.start, self.end)
    }
    // The upper endpoint is a valid stop even if the last interval is shorter
    // than one step. Count backwards from that stop, never from an off-grid value.
    fn decrease(self, value: f64, ticks: u8) -> f64 {
        let offset = (value - self.start) / self.step;
        let rounded = offset.round();
        let tick =
            if value == self.end && (offset - rounded).abs() > f64::EPSILON * offset.abs() * 4. {
                offset.ceil()
            } else {
                rounded
            };
        self.snap(self.start + (tick - f64::from(ticks)) * self.step)
    }

    fn at(self, px_x: Pixels, b: Bounds<Pixels>) -> f64 {
        let fraction = f64::from((px_x - b.left()) / b.size.width.max(px(1.))).clamp(0., 1.);
        self.snap(self.start + fraction * (self.end - self.start))
    }
}

#[derive(Default)]
struct Drag {
    active: Cell<bool>,
    track: Cell<Bounds<Pixels>>,
}

/// A controlled, horizontal range input with mouse dragging, keyboard and accessibility actions.
#[derive(IntoElement)]
pub struct Range {
    id: ElementId,
    label: SharedString,
    scale: Scale,
    value: f64,
    tone: Tone,
    disabled: bool,
    change: Option<Handler<f64>>,
}
impl Range {
    /// Start with the interval 0 through 100 and a step of 1.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, value: f64) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value,
            scale: Scale {
                start: 0.,
                end: 100.,
                step: 1.,
            },
            tone: Tone::Primary,
            disabled: false,
            change: None,
        }
    }
    /// Set an increasing finite interval. Invalid limits leave the previous interval intact.
    pub fn limits(mut self, min: f64, max: f64) -> Self {
        if min < max && (max - min).is_finite() {
            self.scale.start = min;
            self.scale.end = max;
        }
        self
    }
    /// Set the positive increment used for keyboard and mouse input.
    pub fn step(mut self, step: f64) -> Self {
        if step.is_finite() && step > 0. {
            self.scale.step = step;
        }
        self
    }
    /// Set the filled track and thumb color.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Turn off pointer and keyboard events.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Receive the proposed value clamped to the configured interval.
    pub fn on_change(mut self, f: impl Fn(&f64, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Range {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let c = t.swatch(self.tone);
        let scale = self.scale;
        let value = scale.snap(self.value);
        let ratio = ((value - scale.start) / (scale.end - scale.start)) as f32;
        let drag = w
            .use_keyed_state((self.id.clone(), "drag"), cx, |_, _| Rc::<Drag>::default())
            .read(cx)
            .clone();
        let mut outer = div()
            .id(self.id)
            .role(Role::Slider)
            .aria_label(self.label)
            .aria_min_numeric_value(scale.start)
            .aria_max_numeric_value(scale.end)
            .aria_numeric_value(value)
            .aria_numeric_value_step(scale.step)
            .rounded(px(6.))
            .h(px(28.))
            .w_full()
            .flex()
            .items_center()
            .px(px(9.));
        let mut line = div()
            .relative()
            .w_full()
            .h(px(6.))
            .rounded_full()
            .bg(rgb(t.border))
            .child(
                div()
                    .rounded_full()
                    .h_full()
                    .w(relative(ratio))
                    .bg(rgb(c.solid)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(-6.))
                    .left(relative(ratio))
                    .ml(px(-9.))
                    .size(px(18.))
                    .border_2()
                    .border_color(rgb(t.surface))
                    .shadow_sm()
                    .rounded_full()
                    .bg(rgb(c.solid)),
            );
        if let Some(f) = self.change.filter(|_| !self.disabled) {
            let pointer = drag.clone();
            let click = f.clone();
            let keys = f.clone();
            let inc = f.clone();
            let dec = f.clone();
            outer = interactive(outer, &t)
                .on_mouse_down(MouseButton::Left, move |ev, w, cx| {
                    pointer.active.set(true);
                    click(&scale.at(ev.position.x, pointer.track.get()), w, cx);
                })
                .on_key_down(move |ev, w, cx| {
                    let v = match ev.keystroke.key.as_str() {
                        "left" | "down" => scale.decrease(value, 1),
                        "right" | "up" => value + scale.step,
                        "home" => scale.start,
                        "end" => scale.end,
                        "pageup" => value + 10. * scale.step,
                        "pagedown" => scale.decrease(value, 10),
                        _ => return,
                    };
                    cx.stop_propagation();
                    keys(&scale.snap(v), w, cx);
                })
                .on_a11y_action(AccessibleAction::Increment, move |_, w, cx| {
                    inc(&scale.snap(value + scale.step), w, cx)
                })
                .on_a11y_action(AccessibleAction::Decrement, move |_, w, cx| {
                    dec(&scale.decrease(value, 1), w, cx)
                });
            // Listen at the window after a press so dragging beyond the track reaches either endpoint.
            line = line.child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, w, _| {
                        drag.track.set(bounds);
                        let moved = drag.clone();
                        w.on_mouse_event(move |e: &MouseMoveEvent, phase, w, cx| {
                            if phase.bubble() && moved.active.get() {
                                if e.dragging() {
                                    f(&scale.at(e.position.x, bounds), w, cx);
                                } else {
                                    moved.active.set(false);
                                }
                            }
                        });
                        w.on_mouse_event(move |_: &MouseUpEvent, _, _, _| drag.active.set(false));
                    },
                )
                .absolute()
                .inset_0(),
            );
        } else {
            drag.active.set(false);
            outer = outer.opacity(0.5);
        }
        outer.child(line)
    }
}
