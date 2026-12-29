//! Calendar dates and minute-precision local times. Neither is tied to a time zone.
use crate::{
    Button, ButtonVariant, ControlSize, Icon, Select, Theme, Tone,
    controls::{Handler, interactive},
};
use chrono::{Datelike, Months, Timelike};
use gpui::{App, ElementId, FontWeight, Role, Window, div, prelude::*, px, rgb};
use std::rc::Rc;

pub use chrono::{NaiveDate as Date, NaiveTime as Time};

/// A single-date, inline Gregorian calendar. The view owns the selected [`Date`].
#[derive(IntoElement)]
pub struct Datepicker {
    id: ElementId,
    value: Date,
    min: Date,
    max: Date,
    change: Option<Handler<Date>>,
}
impl Datepicker {
    /// The first month shown contains `value`. Month navigation does not change the selection.
    pub fn new(id: impl Into<ElementId>, value: Date) -> Self {
        Self {
            id: id.into(),
            value,
            min: Date::MIN,
            max: Date::MAX,
            change: None,
        }
    }
    /// Limit selection to these dates, inclusive. Reversed bounds are sorted.
    pub fn limits(mut self, a: Date, b: Date) -> Self {
        self.min = a.min(b);
        self.max = a.max(b);
        self
    }
    /// Receive a valid date when a day is activated.
    pub fn on_change(mut self, f: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}

struct Calendar {
    selection: Date,
    first: Date,
}
fn first_of_month(date: Date) -> Date {
    // Every representable month in chrono starts at day one.
    date.with_day(1).unwrap_or(date)
}
impl RenderOnce for Datepicker {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let selected = self.value;
        let start = first_of_month(self.min);
        let end = first_of_month(self.max);
        let state = w.use_keyed_state((self.id.clone(), "month"), cx, |_, _| Calendar {
            selection: selected,
            first: first_of_month(selected),
        });
        let month = state.update(cx, |cal, _| {
            if cal.selection != selected {
                cal.selection = selected;
                cal.first = first_of_month(selected);
            }
            cal.first = cal.first.clamp(start, end);
            cal.first
        });
        let nav = |label: &'static str, icon: Icon, dest: Option<Date>| {
            let state = state.clone();
            let dest = dest.filter(|d| *d >= start && *d <= end);
            Button::icon_only(label, label, icon)
                .size(ControlSize::Small)
                .variant(ButtonVariant::Ghost)
                .tone(Tone::Neutral)
                .disabled(dest.is_none())
                .on_click(move |_, _, cx| {
                    if let Some(dest) = dest {
                        state.update(cx, |cal, cx| {
                            cal.first = dest;
                            cx.notify();
                        });
                    }
                })
        };
        let heading = month.format("%B %Y").to_string();
        let header = div()
            .flex()
            .items_center()
            .justify_between()
            .child(nav(
                "Previous month",
                Icon::Left,
                month.checked_sub_months(Months::new(1)),
            ))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(heading.clone()),
            )
            .child(nav(
                "Next month",
                Icon::Right,
                month.checked_add_months(Months::new(1)),
            ));
        let mut grid = div().w_full().grid().grid_cols(7).gap(px(3.));
        for name in ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] {
            grid = grid.child(
                div()
                    .text_size(px(12.))
                    .py(px(6.))
                    .text_center()
                    .text_color(rgb(t.muted))
                    .child(name),
            );
        }
        for _ in 0..month.weekday().num_days_from_monday() {
            grid = grid.child(div());
        }
        for day in 1..=31 {
            let Some(date) = month.with_day(day) else {
                break;
            };
            let chosen = date == selected;
            let available = date >= self.min && date <= self.max;
            let mut cell = div()
                .id(("day", day))
                .role(Role::Button)
                .aria_label(date.to_string())
                .aria_selected(chosen)
                .h(px(34.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(7.))
                .when(chosen, |e| {
                    e.bg(rgb(t.primary.solid))
                        .text_color(rgb(t.primary.on_solid))
                })
                .when(!available, |e| {
                    e.opacity(0.35).aria_description("Unavailable")
                })
                .child(day.to_string());
            if available && let Some(f) = self.change.clone() {
                cell = interactive(cell, &t)
                    .hover(|s| s.bg(rgb(if chosen { t.primary.hover } else { t.raised })))
                    .on_click(move |_, w, cx| f(&date, w, cx));
            }
            grid = grid.child(cell);
        }
        div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(heading)
            .w_full()
            .max_w(px(350.))
            .p(px(12.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .border_1()
            .rounded(px(12.))
            .text_size(px(14.))
            .text_color(rgb(t.text))
            .border_color(rgb(t.border))
            .bg(rgb(t.surface))
            .child(header)
            .child(grid)
    }
}

/// A 24-hour picker with separate keyboard-accessible hour and minute lists.
#[derive(IntoElement)]
pub struct Timepicker {
    id: ElementId,
    value: Time,
    step: u8,
    change: Option<Handler<Time>>,
}
impl Timepicker {
    /// Initialize the hour and minute. Each edit returns a time with zero seconds.
    pub fn new(id: impl Into<ElementId>, value: Time) -> Self {
        Self {
            id: id.into(),
            value,
            step: 1,
            change: None,
        }
    }
    /// Offer intervals of 1–60 minutes. An existing off-grid minute remains selectable.
    pub fn minute_step(mut self, step: u8) -> Self {
        self.step = step.clamp(1, 60);
        self
    }
    /// Receive a local wall-clock time.
    pub fn on_change(mut self, f: impl Fn(&Time, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for Timepicker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let hour = self.value.hour();
        let minute = self.value.minute();
        let minutes: Vec<u32> = (0..60)
            .filter(|m| *m == minute || m % u32::from(self.step) == 0)
            .collect();
        let h = self.change.clone();
        let hours = Select::new("hours", "Hour", (0..24).map(|i| format!("{i:02}")))
            .selected(Some(hour as usize))
            .disabled(h.is_none())
            .on_select(move |i, w, cx| {
                if let (Some(f), Some(v)) = (&h, Time::from_hms_opt(*i as u32, minute, 0)) {
                    f(&v, w, cx);
                }
            });
        let mins = Select::new(
            "minutes",
            "Minute",
            minutes.iter().map(|i| format!("{i:02}")),
        )
        .selected(minutes.iter().position(|m| *m == minute))
        .disabled(self.change.is_none())
        .on_select(move |i, w, cx| {
            if let Some(f) = &self.change
                && let Some(&m) = minutes.get(*i)
                && let Some(v) = Time::from_hms_opt(hour, m, 0)
            {
                f(&v, w, cx);
            }
        });
        div()
            .id(self.id)
            .role(Role::Group)
            .aria_label("Time")
            .flex()
            .items_center()
            .gap(px(8.))
            .text_color(rgb(Theme::current(cx).text))
            .child(div().w(px(86.)).child(hours))
            .child(":")
            .child(div().w(px(86.)).child(mins))
    }
}
