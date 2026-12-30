//! Controlled navigation. Tab and breadcrumb indices start at zero, page numbers at one.
use crate::{
    Icon, Theme,
    controls::{Handler, interactive},
};
use gpui::{
    AnyElement, App, ElementId, FontWeight, Role, SharedString, Window, div, prelude::*, px, rgb,
};
use std::rc::Rc;

/// A horizontal tab strip. Render the active panel in the parent view.
#[derive(IntoElement)]
#[must_use]
pub struct Tabs {
    id: ElementId,
    labels: Vec<SharedString>,
    segmented: bool,
    selected: usize,
    change: Option<Handler<usize>>,
}
impl Tabs {
    /// Create a tab list. Out-of-range selection falls back to the last tab.
    pub fn new(
        id: impl Into<ElementId>,
        labels: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
    ) -> Self {
        let labels: Vec<_> = labels.into_iter().map(Into::into).collect();
        let selected = selected.min(labels.len().saturating_sub(1));
        Self {
            id: id.into(),
            labels,
            segmented: false,
            selected,
            change: None,
        }
    }
    /// Receive a zero-based index when a different tab is requested.
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let rtl = crate::Locale::is_rtl(cx);
        let style = crate::Appearance::current(cx);
        let count = self.labels.len();
        let selected = self.selected;
        let mut tabs = div()
            .id(self.id.clone())
            .role(Role::TabList)
            .flex()
            .when(rtl, |e| e.flex_row_reverse())
            .gap(px(4.))
            .when(!self.segmented, |e| e.border_b_1())
            .when(self.segmented, |e| {
                e.bg(rgb(t.raised))
                    .rounded(px(style.radius.into()))
                    .p(px(3.))
            })
            .border_color(rgb(t.border))
            .text_size(px(14.))
            .font_weight(FontWeight::SEMIBOLD);
        // Keep focus handles stable across renders, including a change in the number of tabs.
        let handles: Rc<Vec<_>> = Rc::new(
            (0..count)
                .map(|i| {
                    let key = (self.id.clone(), format!("tab-focus-{i}"));
                    window
                        .use_keyed_state(key, cx, |_, cx| cx.focus_handle())
                        .read(cx)
                        .clone()
                })
                .collect(),
        );
        for (i, label) in self.labels.into_iter().enumerate() {
            let active = i == selected;
            let mut item = div()
                .id(("tab", i))
                .role(Role::Tab)
                .aria_label(label.clone())
                .aria_selected(active)
                .px(px(14.))
                .py(px(10.))
                .when(!self.segmented, |e| e.border_b_2())
                .when(self.segmented, |e| {
                    e.py(px(6.))
                        .rounded(px(style.radius.saturating_sub(2).into()))
                        .when(active, |e| e.bg(rgb(t.surface)).shadow_sm())
                })
                .border_color(rgb(if active { t.primary.solid } else { t.border }))
                .text_color(rgb(if active { t.primary.text } else { t.muted }))
                .child(label);
            if let Some(handler) = self.change.clone() {
                let keys = handler.clone();
                let group = handles.clone();
                item = interactive(item, &t)
                    .track_focus(&handles[i].clone().tab_stop(active))
                    .hover(|s| s.text_color(rgb(t.primary.text)).bg(rgb(t.raised)))
                    .on_click(move |_, w, cx| {
                        if !active {
                            handler(&i, w, cx)
                        }
                    })
                    .on_key_down(move |event, w, cx| {
                        if event.keystroke.modifiers.modified() {
                            return;
                        }
                        let key = match (rtl, event.keystroke.key.as_str()) {
                            (true, "left") => "right",
                            (true, "right") => "left",
                            (_, key) => key,
                        };
                        let index = match key {
                            "left" => {
                                if i == 0 {
                                    count - 1
                                } else {
                                    i - 1
                                }
                            }
                            "right" => (i + 1) % count,
                            "home" => 0,
                            "end" => count - 1,
                            _ => return,
                        };
                        cx.stop_propagation();
                        w.focus(&group[index], cx);
                        if index != selected {
                            keys(&index, w, cx);
                        }
                    });
            }
            tabs = tabs.child(item);
        }
        tabs
    }
}

/// A path with clickable ancestors and a static current location.
#[derive(IntoElement)]
#[must_use]
pub struct Breadcrumb {
    id: ElementId,
    path: Vec<SharedString>,
    navigate: Option<Handler<usize>>,
}
impl Breadcrumb {
    /// Supply labels from root to the current page.
    pub fn new(
        id: impl Into<ElementId>,
        path: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            path: path.into_iter().map(Into::into).collect(),
            navigate: None,
        }
    }
    /// Receive the ancestor's zero-based index.
    pub fn on_navigate(
        mut self,
        handler: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.navigate = Some(Rc::new(handler));
        self
    }
}
impl RenderOnce for Breadcrumb {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let len = self.path.len();
        let rtl = crate::Locale::is_rtl(cx);
        let mut row = div()
            .id(self.id)
            .role(Role::Navigation)
            .aria_label(crate::Locale::text(cx, "Breadcrumb"))
            .flex()
            .when(rtl, |e| e.flex_row_reverse())
            .flex_wrap()
            .items_center()
            .gap(px(9.))
            .text_size(px(13.))
            .text_color(rgb(t.muted));
        for (i, label) in self.path.into_iter().enumerate() {
            if i > 0 {
                row = row.child(
                    if rtl { Icon::Left } else { Icon::Right }
                        .svg(14.)
                        .text_color(rgb(t.muted)),
                );
            }
            if i + 1 == len {
                row = row.child(
                    div()
                        .text_color(rgb(t.text))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(label),
                );
            } else if let Some(f) = self.navigate.clone() {
                row = row.child(
                    interactive(
                        div()
                            .id(("crumb", i))
                            .role(Role::Link)
                            .aria_label(label.clone()),
                        &t,
                    )
                    .rounded(px(3.))
                    .hover(|s| s.text_color(rgb(t.primary.text)).underline())
                    .on_click(move |_, w, cx| f(&i, w, cx))
                    .child(label),
                );
            } else {
                row = row.child(label);
            }
        }
        row
    }
}

/// A bounded, one-based page selector. Even a million pages creates at most nine cells.
#[derive(IntoElement)]
#[must_use]
pub struct Pagination {
    id: ElementId,
    current: usize,
    total: usize,
    change: Option<Handler<usize>>,
}
impl Pagination {
    /// Clamp the current page to the available range. Zero pages renders an empty control.
    pub fn new(id: impl Into<ElementId>, current: usize, total: usize) -> Self {
        Self {
            id: id.into(),
            current: current.max(1).min(total),
            total,
            change: None,
        }
    }
    /// The normalized, one-based page number or `None` when the result set is empty.
    pub fn current(&self) -> Option<usize> {
        (self.total > 0).then_some(self.current)
    }
    /// Receive a one-based destination for previous, next or a numbered page.
    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(handler));
        self
    }

    fn pages(&self) -> Vec<Option<usize>> {
        if self.total <= 7 {
            return (1..=self.total).map(Some).collect();
        }
        let mut pages = vec![Some(1)];
        // Endpoints remain visible. A single missing page takes the same space as an ellipsis.
        let (first, last) = if self.current <= 4 {
            (2, 5)
        } else if self.current >= self.total - 3 {
            (self.total - 4, self.total - 1)
        } else {
            (self.current - 1, self.current + 1)
        };
        if first > 2 {
            pages.push(None);
        }
        pages.extend((first..=last).map(Some));
        if last < self.total - 1 {
            pages.push(None);
        }
        pages.push(Some(self.total));
        pages
    }
}
impl RenderOnce for Pagination {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let rtl = crate::Locale::is_rtl(cx);
        let mut row = div()
            .id(self.id.clone())
            .role(Role::Navigation)
            .aria_label(crate::Locale::text(cx, "Pagination"))
            .flex()
            .when(rtl, |e| e.flex_row_reverse())
            .items_center()
            .text_size(px(14.))
            .text_color(rgb(t.muted));
        if self.total == 0 {
            return row;
        }
        let pages = self.pages();
        let end = pages.len() + 1;
        for slot in 0..=end {
            let (id, dest, name, content) = if slot == 0 {
                (
                    ElementId::from("prev"),
                    self.current.saturating_sub(1),
                    crate::Locale::text(cx, "Previous page").to_string(),
                    if rtl { Icon::Right } else { Icon::Left }
                        .svg(16.)
                        .text_color(rgb(t.muted))
                        .into_any_element(),
                )
            } else if slot == end {
                (
                    ElementId::from("next"),
                    self.current.saturating_add(1),
                    crate::Locale::text(cx, "Next page").to_string(),
                    if rtl { Icon::Left } else { Icon::Right }
                        .svg(16.)
                        .text_color(rgb(t.muted))
                        .into_any_element(),
                )
            } else if let Some(page) = pages[slot - 1] {
                (
                    ElementId::from(("page", page)),
                    page,
                    format!("{} {page}", crate::Locale::text(cx, "Page")),
                    page.to_string().into_any_element(),
                )
            } else {
                row = row.child(
                    div()
                        .flex()
                        .items_center()
                        .justify_center()
                        .w(px(32.))
                        .h(px(36.))
                        .bg(rgb(t.surface))
                        .border_y_1()
                        .border_r_1()
                        .border_color(rgb(t.border))
                        .child("…"),
                );
                continue;
            };
            let active = slot != 0 && slot != end && dest == self.current;
            let disabled =
                dest == 0 || dest > self.total || (slot == end && self.current == self.total);
            let mut cell = div()
                .id(id)
                .role(Role::Button)
                .aria_label(name)
                .aria_selected(active)
                .flex()
                .items_center()
                .justify_center()
                .min_w(px(36.))
                .px(px(7.))
                .h(px(36.))
                .border_y_1()
                .border_r_1()
                .border_color(rgb(t.border))
                .bg(rgb(t.surface))
                .when(slot == if rtl { end } else { 0 }, |el| {
                    el.border_l_1().rounded_l(px(8.))
                })
                .when(slot == if rtl { 0 } else { end }, |el| el.rounded_r(px(8.)))
                .when(active, |el| {
                    el.bg(rgb(t.primary.soft))
                        .text_color(rgb(t.primary.text))
                        .font_weight(FontWeight::SEMIBOLD)
                })
                .when(disabled, |el| {
                    el.opacity(0.45)
                        .aria_description(crate::Locale::text(cx, "Disabled"))
                })
                .child(content);
            if !active
                && !disabled
                && let Some(f) = self.change.clone()
            {
                cell = interactive(cell, &t)
                    .hover(|s| s.bg(rgb(t.raised)).text_color(rgb(t.text)))
                    .on_click(move |_, w, cx| f(&dest, w, cx));
            }
            row = row.child(cell);
        }
        row
    }
}

/// A controlled disclosure section. Stack sections to form a multi-panel accordion.
#[derive(IntoElement)]
#[must_use]
pub struct Accordion {
    id: ElementId,
    label: SharedString,
    open: bool,
    children: Vec<AnyElement>,
    change: Option<Handler<bool>>,
}
impl Accordion {
    /// Create a section with the given title and current expansion state.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>, open: bool) -> Self {
        Self {
            id: id.into(),
            label: title.into(),
            open,
            children: Vec::new(),
            change: None,
        }
    }
    /// Receive the proposed expanded state when the header is activated.
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(handler));
        self
    }
}
impl ParentElement for Accordion {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}
impl RenderOnce for Accordion {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let open = self.open;
        let mut head = div()
            .id("header")
            .role(Role::Button)
            .aria_expanded(open)
            .aria_label(self.label.clone())
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.))
            .p(px(14.))
            .rounded(px(8.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(rgb(t.text))
            .when(open, |e| e.bg(rgb(t.raised)))
            .child(self.label)
            .child(
                if open { Icon::Up } else { Icon::Down }
                    .svg(16.)
                    .text_color(rgb(t.muted)),
            );
        if let Some(handler) = self.change {
            head = interactive(head, &t)
                .hover(|s| s.bg(rgb(t.raised)))
                .on_click(move |_, w, cx| handler(&!open, w, cx));
        }
        div()
            .id(self.id)
            .w_full()
            .flex()
            .flex_col()
            .text_size(px(14.))
            .border_1()
            .border_color(rgb(t.border))
            .rounded(px(9.))
            .bg(rgb(t.surface))
            .child(head)
            .when(open, |el| {
                el.child(
                    div()
                        .p(px(14.))
                        .flex()
                        .flex_col()
                        .gap(px(10.))
                        .text_color(rgb(t.muted))
                        .children(self.children),
                )
            })
    }
}

/// A single-choice strip with roving focus, Home, End and wrapping arrow keys.
#[derive(IntoElement)]
pub struct SegmentedControl {
    tabs: Tabs,
    disabled: bool,
}
impl SegmentedControl {
    /// Select one segment by zero-based index.
    pub fn new(
        id: impl Into<ElementId>,
        labels: impl IntoIterator<Item = impl Into<SharedString>>,
        selected: usize,
    ) -> Self {
        let mut tabs = Tabs::new(id, labels, selected);
        tabs.segmented = true;
        Self {
            tabs,
            disabled: false,
        }
    }
    /// Disable interaction across the entire group.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Receive the proposed segment index.
    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.tabs = self.tabs.on_change(f);
        self
    }
}
impl RenderOnce for SegmentedControl {
    fn render(mut self, _: &mut Window, _: &mut App) -> impl IntoElement {
        if self.disabled {
            self.tabs.change = None;
        }
        div()
            .when(self.disabled, |e| e.opacity(0.5))
            .child(self.tabs)
    }
}
