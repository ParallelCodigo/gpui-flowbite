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
    markers: std::collections::BTreeSet<Date>,
    span: Option<(Date, Date)>,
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
            markers: Default::default(),
            span: None,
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

struct MonthState {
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
        let rtl = crate::Locale::is_rtl(cx);
        let start = first_of_month(self.min);
        let end = first_of_month(self.max);
        let state = w.use_keyed_state((self.id.clone(), "month"), cx, |_, _| MonthState {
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
            Button::icon_only(label, crate::Locale::text(cx, label), icon)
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
        let heading = format!(
            "{} {}",
            crate::Locale::text(cx, &month.format("%B").to_string()),
            month.format("%Y")
        );
        let header = div()
            .flex()
            .when(rtl, |e| e.flex_row_reverse())
            .items_center()
            .justify_between()
            .child(nav(
                "Previous month",
                if rtl { Icon::Right } else { Icon::Left },
                month.checked_sub_months(Months::new(1)),
            ))
            .child(
                div()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(heading.clone()),
            )
            .child(nav(
                "Next month",
                if rtl { Icon::Left } else { Icon::Right },
                month.checked_add_months(Months::new(1)),
            ));
        let mut grid = div().w_full().grid().grid_cols(7).gap(px(3.));
        let mut days = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
        if rtl {
            days.reverse();
        }
        for name in days {
            grid = grid.child(
                div()
                    .text_size(px(12.))
                    .py(px(6.))
                    .text_center()
                    .text_color(rgb(t.muted))
                    .child(crate::Locale::text(cx, name)),
            );
        }
        // Reverse cells within a week, keeping the weeks themselves in chronological order.
        let offset = month.weekday().num_days_from_monday();
        for cell_index in 0..42 {
            let slot = if rtl {
                cell_index / 7 * 7 + 6 - cell_index % 7
            } else {
                cell_index
            };
            let day = (slot + 1u32).saturating_sub(offset);
            let Some(date) = month.with_day(day) else {
                grid = grid.child(div());
                continue;
            };
            let chosen = date == selected;
            let marked = self.markers.contains(&date);
            let in_range = self.span.is_some_and(|(a, b)| date >= a && date <= b);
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
                .when(in_range, |e| {
                    e.bg(rgb(t.primary.soft)).text_color(rgb(t.primary.text))
                })
                .when(marked, |e| {
                    e.border_b_2()
                        .border_color(rgb(t.success.solid))
                        .font_weight(FontWeight::BOLD)
                        .aria_description(crate::Locale::text(cx, "Event"))
                })
                .when(chosen, |e| {
                    e.bg(rgb(t.primary.solid))
                        .text_color(rgb(t.primary.on_solid))
                })
                .when(!available, |e| {
                    e.opacity(0.35)
                        .aria_description(crate::Locale::text(cx, "Unavailable"))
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
        let hours = Select::new(
            "hours",
            crate::Locale::text(cx, "Hour"),
            (0..24).map(|i| format!("{i:02}")),
        )
        .selected(Some(hour as usize))
        .disabled(h.is_none())
        .on_select(move |i, w, cx| {
            if let (Some(f), Some(v)) = (&h, Time::from_hms_opt(*i as u32, minute, 0)) {
                f(&v, w, cx);
            }
        });
        let mins = Select::new(
            "minutes",
            crate::Locale::text(cx, "Minute"),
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
            .aria_label(crate::Locale::text(cx, "Time"))
            .flex()
            .items_center()
            .gap(px(8.))
            .text_color(rgb(Theme::current(cx).text))
            .child(div().w(px(86.)).child(hours))
            .child(":")
            .child(div().w(px(86.)).child(mins))
    }
}

/// A month calendar with highlighted event dates and a controlled day selection.
#[cfg(feature = "desktop")]
#[derive(IntoElement)]
pub struct Calendar(Datepicker);
#[cfg(feature = "desktop")]
impl Calendar {
    /// Open on the month containing the active day.
    pub fn new(id: impl Into<ElementId>, active: Date) -> Self {
        Self(Datepicker::new(id, active))
    }
    /// Underline dates that have entries. Duplicate dates only get one marker.
    pub fn events(mut self, dates: impl IntoIterator<Item = Date>) -> Self {
        self.0.markers = dates.into_iter().collect();
        self
    }
    /// Limit navigation and selection to this inclusive interval.
    pub fn limits(mut self, a: Date, b: Date) -> Self {
        self.0 = self.0.limits(a, b);
        self
    }
    /// Receive a date when activated.
    pub fn on_change(mut self, f: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self {
        self.0 = self.0.on_change(f);
        self
    }
}
#[cfg(feature = "desktop")]
impl RenderOnce for Calendar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

/// Two linked calendars for an inclusive date interval. Each endpoint constrains the other.
#[cfg(feature = "desktop")]
#[derive(IntoElement)]
pub struct DateRangePicker {
    id: ElementId,
    start: Date,
    end: Date,
    change: Option<Handler<(Date, Date)>>,
}
#[cfg(feature = "desktop")]
impl DateRangePicker {
    /// Sort reversed endpoints and highlight the interval on both calendars.
    pub fn new(id: impl Into<ElementId>, a: Date, b: Date) -> Self {
        Self {
            id: id.into(),
            start: a.min(b),
            end: a.max(b),
            change: None,
        }
    }
    /// Receive the complete pair after a change to either endpoint.
    pub fn on_change(mut self, f: impl Fn(&(Date, Date), &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
#[cfg(feature = "desktop")]
impl RenderOnce for DateRangePicker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (a, b) = (self.start, self.end);
        let mut start = Datepicker::new("start", a).limits(Date::MIN, b);
        let mut end = Datepicker::new("end", b).limits(a, Date::MAX);
        start.span = Some((a, b));
        end.span = Some((a, b));
        if let Some(f) = self.change {
            let first = f.clone();
            start = start.on_change(move |d, w, cx| first(&(*d, b), w, cx));
            end = end.on_change(move |d, w, cx| f(&(a, *d), w, cx));
        }
        let panel = |name: &str, date: Date, picker: Datepicker| {
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .w(px(315.))
                .max_w_full()
                .child(format!("{} · {}", crate::Locale::text(cx, name), date))
                .child(picker)
        };
        crate::essentials::row(cx)
            .id(self.id)
            .flex_wrap()
            .child(panel("Start", a, start))
            .child(panel("End", b, end))
    }
}
