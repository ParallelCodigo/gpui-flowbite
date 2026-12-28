//! Structured values and accessible, non-virtualized tables.
use crate::{
    Icon, Theme,
    controls::{Handler, interactive},
};
use gpui::{
    AnyElement, App, ElementId, FontWeight, Role, SharedString, Window, div, prelude::*, px, rgb,
};
use std::rc::Rc;

/// Five stars. Omit the change callback to show a read-only rating.
#[derive(IntoElement)]
#[must_use]
pub struct Rating {
    id: ElementId,
    label: SharedString,
    value: u8,
    change: Option<Handler<u8>>,
}
impl Rating {
    /// Values greater than five are clamped. Zero displays five empty stars.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, value: u8) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: value.min(5),
            change: None,
        }
    }
    /// Make all five stars interactive and receive a one-based score.
    pub fn on_change(mut self, handler: impl Fn(&u8, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(handler));
        self
    }
}
impl RenderOnce for Rating {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(cx);
        let mut row = div()
            .id(self.id)
            .flex()
            .items_center()
            .gap(px(3.))
            .aria_label(self.label);
        row = if self.change.is_some() {
            row.role(Role::RadioGroup)
        } else {
            row.role(Role::Meter)
                .aria_min_numeric_value(0.)
                .aria_max_numeric_value(5.)
                .aria_numeric_value(self.value.into())
        };
        for score in 1u8..=5 {
            let star = Icon::Star.svg(21.).text_color(rgb(if score <= self.value {
                0xf6ad17
            } else {
                theme.track
            }));
            if let Some(f) = self.change.clone() {
                let choice = div()
                    .id(("rating", usize::from(score)))
                    .rounded(px(4.))
                    .p(px(1.))
                    .role(Role::RadioButton)
                    .aria_label(format!("{score} out of 5"))
                    .aria_toggled(if score == self.value {
                        gpui::Toggled::True
                    } else {
                        gpui::Toggled::False
                    });
                row = row.child(
                    interactive(choice, &theme)
                        .hover(|s| s.bg(rgb(theme.warning.soft)))
                        .on_click(move |_, w, cx| f(&score, w, cx))
                        .child(star),
                );
            } else {
                row = row.child(star);
            }
        }
        row
    }
}

/// A table with equal-width columns and optional zebra striping.
///
/// Column count is checked by Rust. Use [`IntoElement::into_any_element`] when
/// mixing text, badges or other element types in one row. Paginate large datasets.
#[derive(IntoElement)]
#[must_use]
pub struct Table<const N: usize> {
    id: ElementId,
    headings: [SharedString; N],
    rows: Vec<[AnyElement; N]>,
    striped: bool,
}
impl<const N: usize> Table<N> {
    /// Define column headings. Their count determines the length of every row.
    pub fn new(id: impl Into<ElementId>, headings: [impl Into<SharedString>; N]) -> Self {
        Self {
            id: id.into(),
            headings: headings.map(Into::into),
            rows: Vec::new(),
            striped: false,
        }
    }
    /// Append one data row with a cell for each heading.
    pub fn row(mut self, cells: [impl IntoElement; N]) -> Self {
        self.rows.push(cells.map(IntoElement::into_any_element));
        self
    }
    /// Apply alternating row backgrounds.
    pub fn striped(mut self) -> Self {
        self.striped = true;
        self
    }
}
impl<const N: usize> RenderOnce for Table<N> {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let mut header = div()
            .id("head")
            .role(Role::Row)
            .aria_row_index(0)
            .flex()
            .w_full()
            .bg(rgb(t.raised))
            .text_size(px(12.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(t.muted));
        for (column, title) in self.headings.into_iter().enumerate() {
            header = header.child(
                div()
                    .id(("col", column))
                    .role(Role::ColumnHeader)
                    .aria_column_index(column)
                    .aria_label(title.clone())
                    .flex_1()
                    .min_w_0()
                    .p(px(12.))
                    .child(title),
            );
        }
        let mut body = div()
            .id(self.id)
            .role(Role::Table)
            .aria_column_count(N)
            .aria_row_count(self.rows.len() + 1)
            .flex()
            .flex_col()
            .w_full()
            .border_1()
            .border_color(rgb(t.border))
            .rounded(px(10.))
            .overflow_hidden()
            .bg(rgb(t.surface))
            .text_color(rgb(t.text))
            .text_size(px(14.))
            .child(header);
        for (i, cells) in self.rows.into_iter().enumerate() {
            let mut row = div()
                .id(("row", i))
                .role(Role::Row)
                .aria_row_index(i + 1)
                .flex()
                .w_full()
                .items_center()
                .border_t_1()
                .border_color(rgb(t.border))
                .when(self.striped && i % 2 == 1, |el| el.bg(rgb(t.canvas)))
                .hover(|s| s.bg(rgb(t.raised)));
            for (column, cell) in cells.into_iter().enumerate() {
                row = row.child(
                    div()
                        .id(("cell", column))
                        .role(Role::Cell)
                        .aria_column_index(column)
                        .flex()
                        .items_center()
                        .flex_1()
                        .min_w_0()
                        .p(px(12.))
                        .child(cell),
                );
            }
            body = body.child(row);
        }
        body
    }
}
