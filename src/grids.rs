//! Fixed-height lists and tables. The row factory runs only for measurement and the viewport.
use crate::{
    Appearance, Icon, Locale, Theme,
    controls::{Handler, interactive},
    essentials::row,
};
use gpui::{
    AnyElement, App, ElementId, Role, SharedString, UniformListScrollHandle, Window, div,
    prelude::*, px, rgb, uniform_list,
};
use std::rc::Rc;
type RowFactory = Box<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;

/// A fixed-height, virtualized column backed by GPUI's uniform list.
/// Capture shared data or an entity in the row factory instead of cloning the entire dataset.
#[derive(IntoElement)]
pub struct VirtualList {
    id: ElementId,
    count: usize,
    height: f32,
    row_height: f32,
    render_row: RowFactory,
    scroll: Option<UniformListScrollHandle>,
}
impl VirtualList {
    /// Create a list of `count` rows. Each row receives its zero-based index.
    /// GPUI may request the same row more than once, so the factory should be side-effect free.
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        count: usize,
        render: impl Fn(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            count,
            height: 320.,
            row_height: 36.,
            scroll: None,
            render_row: Box::new(move |i, w, cx| render(i, w, cx).into_any_element()),
        }
    }
    /// Set the viewport height, in logical pixels.
    pub fn height(mut self, px: f32) -> Self {
        self.height = px.max(1.);
        self
    }
    /// Set the uniform height of every row in logical pixels. Overflow is clipped.
    pub fn row_height(mut self, px: f32) -> Self {
        self.row_height = px.max(1.);
        self
    }
    /// Supply a persistent handle to jump to a row or read the current scroll offset.
    pub fn track_scroll(mut self, handle: &UniformListScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }
}
impl RenderOnce for VirtualList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let make = self.render_row;
        let height = px(self.row_height);
        let mut list = uniform_list(self.id, self.count, move |range, w, cx| {
            range
                .map(|i| {
                    div()
                        .id(("row", i))
                        .w_full()
                        .h(height)
                        .overflow_hidden()
                        .child(make(i, w, cx))
                })
                .collect()
        })
        .w_full()
        .h(px(self.height))
        .flex_none();
        if let Some(scroll) = self.scroll {
            list = list.track_scroll(&scroll);
        }
        list
    }
}

/// Sort request from a table heading. The host controls data access and ordering.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Sort {
    /// Zero-based index of the requested column.
    pub column: usize,
    /// True for descending order.
    pub descending: bool,
}
impl Sort {
    /// Clicking a different column starts ascending. Repeat to invert the order.
    pub fn toggle(current: Option<Self>, column: usize) -> Self {
        Self {
            column,
            descending: current.is_some_and(|s| s.column == column && !s.descending),
        }
    }
}

/// A virtualized data grid with fixed headings, controlled sorting and single-row selection.
/// The row factory supplies display values in the requested display order.
#[derive(IntoElement)]
pub struct DataTable {
    id: ElementId,
    headings: Vec<SharedString>,
    count: usize,
    cells: Box<dyn Fn(usize) -> Vec<SharedString>>,
    selected: Option<usize>,
    sort: Option<Sort>,
    select: Option<Handler<usize>>,
    order: Option<Handler<Sort>>,
    height: f32,
    scroll: Option<UniformListScrollHandle>,
}
impl DataTable {
    /// Create a table without allocating all its rows. Extra cells are ignored, missing ones are blank.
    pub fn new<I, S>(
        id: impl Into<ElementId>,
        headings: impl IntoIterator<Item = impl Into<SharedString>>,
        count: usize,
        values: impl Fn(usize) -> I + 'static,
    ) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<SharedString>,
    {
        let headings: Vec<_> = headings.into_iter().map(Into::into).collect();
        let cols = headings.len();
        Self {
            id: id.into(),
            headings,
            count,
            cells: Box::new(move |i| values(i).into_iter().take(cols).map(Into::into).collect()),
            selected: None,
            sort: None,
            select: None,
            order: None,
            height: 300.,
            scroll: None,
        }
    }
    /// Specify the body height, excluding column headings.
    pub fn height(mut self, h: f32) -> Self {
        self.height = h.max(1.);
        self
    }
    /// Set the current display-row index, or clear the selection.
    pub fn selected(mut self, index: Option<usize>) -> Self {
        self.selected = index.filter(|i| *i < self.count);
        self
    }
    /// Show a sort indicator. Your provider is responsible for the corresponding order.
    pub fn sort(mut self, sort: Option<Sort>) -> Self {
        self.sort = sort;
        self
    }
    /// Receive sort requests from the column headings.
    pub fn on_sort(mut self, f: impl Fn(&Sort, &mut Window, &mut App) + 'static) -> Self {
        self.order = Some(Rc::new(f));
        self
    }
    /// Receive the display index of a row on click, Enter or Space.
    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.select = Some(Rc::new(f));
        self
    }
    /// Attach an external scroll handle to the body.
    pub fn track_scroll(mut self, handle: &UniformListScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }
}
impl RenderOnce for DataTable {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = Appearance::current(cx);
        let t = style.theme(cx);
        let count = self.count;
        let cols = self.headings.len();
        let mut headings = row(cx)
            .id("headers")
            .role(Role::Row)
            .w_full()
            .bg(rgb(t.raised))
            .px(px(8.))
            .flex_none();
        for (j, name) in self.headings.into_iter().enumerate() {
            let mut header = row(cx)
                .id(("column", j))
                .role(Role::ColumnHeader)
                .aria_column_index(j)
                .aria_label(name.clone())
                .min_w_0()
                .flex_1()
                .py(px(9.))
                .child(div().truncate().child(name))
                .when_some(self.sort.filter(|s| s.column == j), |e, s| {
                    e.child(
                        if s.descending { Icon::Down } else { Icon::Up }
                            .svg(14.)
                            .text_color(rgb(t.primary.text)),
                    )
                });
            if let Some(f) = self.order.clone() {
                let next = Sort::toggle(self.sort, j);
                header = interactive(header, &t)
                    .hover(|s| s.text_color(rgb(t.primary.text)))
                    .on_click(move |_, w, cx| f(&next, w, cx));
            }
            headings = headings.child(header);
        }
        let selected = self.selected;
        let scroll = self.scroll.unwrap_or_else(|| {
            w.use_keyed_state((self.id.clone(), "table-scroll"), cx, |_, _| {
                UniformListScrollHandle::default()
            })
            .read(cx)
            .clone()
        });
        let navigate = scroll.clone();
        let mut root = div()
            .id(self.id)
            .role(Role::Grid)
            .aria_row_count(count)
            .aria_column_count(cols)
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .border_1()
            .border_color(rgb(t.border))
            .rounded(px(style.radius.into()))
            .bg(rgb(t.surface))
            .text_color(rgb(t.text))
            .child(headings);
        if count == 0 || cols == 0 {
            return root.child(div().p(px(12.)).child(Locale::text(cx, "No results")));
        }
        if let Some(f) = self.select.clone() {
            root = root.on_key_down(move |ev, w, cx| {
                if ev.keystroke.modifiers.modified() {
                    return;
                }
                let i = match ev.keystroke.key.as_str() {
                    "home" => 0,
                    "end" => count - 1,
                    "up" => selected.unwrap_or(0).saturating_sub(1),
                    "down" => selected.map_or(0, |i| (i + 1).min(count - 1)),
                    _ => return,
                };
                navigate.scroll_to_item(i, gpui::ScrollStrategy::Nearest);
                f(&i, w, cx);
                cx.stop_propagation();
            });
        }
        let height = style.control();
        let select = self.select;
        let cells = self.cells;
        let body = VirtualList::new("records", count, move |i, _, cx| {
            let mut values = cells(i).into_iter();
            let active = Some(i) == selected;
            let mut record = row(cx)
                .id(("record", i))
                .role(Role::Row)
                .aria_row_index(i)
                .aria_selected(active)
                .w_full()
                .h_full()
                .px(px(8.))
                .border_b_1()
                .border_color(rgb(t.border))
                .when(active, |e| {
                    e.bg(rgb(t.primary.soft)).text_color(rgb(t.primary.text))
                });
            for j in 0..cols {
                record = record.child(
                    div()
                        .id(("cell", j))
                        .role(Role::Cell)
                        .aria_column_index(j)
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .child(values.next().unwrap_or_default()),
                );
            }
            if let Some(f) = select.clone() {
                record = interactive(record, &t)
                    .hover(|e| e.bg(rgb(t.raised)))
                    .on_click(move |_, w, cx| f(&i, w, cx));
            }
            record
        })
        .track_scroll(&scroll)
        .height(self.height)
        .row_height(height);
        root.child(body)
    }
}

/// One item in a hierarchical outline. IDs must be unique across the tree.
#[derive(Clone, Debug)]
pub struct TreeNode {
    id: usize,
    label: SharedString,
    children: Vec<TreeNode>,
    expanded: bool,
}
impl TreeNode {
    /// Create a leaf with a stable application ID.
    pub fn new(id: usize, label: impl Into<SharedString>) -> Self {
        Self {
            id,
            label: label.into(),
            children: vec![],
            expanded: false,
        }
    }
    /// Make this item a branch by supplying its children and current expansion state.
    pub fn branch(mut self, children: impl IntoIterator<Item = Self>, expanded: bool) -> Self {
        self.children = children.into_iter().collect();
        self.expanded = expanded;
        self
    }
}

/// A controlled tree. Collapsed branches are excluded from keyboard navigation and painting.
#[derive(IntoElement)]
pub struct TreeView {
    id: ElementId,
    nodes: Vec<TreeNode>,
    selected: Option<usize>,
    select: Option<Handler<usize>>,
    toggle: Option<Handler<usize>>,
}
impl TreeView {
    /// Provide the roots of the outline in display order.
    pub fn new(id: impl Into<ElementId>, nodes: impl IntoIterator<Item = TreeNode>) -> Self {
        Self {
            id: id.into(),
            nodes: nodes.into_iter().collect(),
            selected: None,
            select: None,
            toggle: None,
        }
    }
    /// Highlight an application ID.
    pub fn selected(mut self, id: Option<usize>) -> Self {
        self.selected = id;
        self
    }
    /// Receive an item ID when the user activates its label.
    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.select = Some(Rc::new(f));
        self
    }
    /// Receive a branch ID to expand or collapse.
    pub fn on_toggle(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.toggle = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for TreeView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let rtl = Locale::is_rtl(cx);
        let mut stack: Vec<_> = self.nodes.into_iter().rev().map(|n| (0usize, n)).collect();
        let mut visible = Vec::new();
        while let Some((depth, node)) = stack.pop() {
            let branch = !node.children.is_empty();
            visible.push((depth, node.id, node.label, branch, node.expanded));
            if node.expanded {
                stack.extend(node.children.into_iter().rev().map(|n| (depth + 1, n)));
            }
        }
        let handles: Rc<Vec<_>> = Rc::new(
            visible
                .iter()
                .map(|(_, id, _, _, _)| {
                    w.use_keyed_state((self.id.clone(), format!("node-{id}")), cx, |_, cx| {
                        cx.focus_handle()
                    })
                    .read(cx)
                    .clone()
                })
                .collect(),
        );
        let mut tree = div()
            .id(self.id)
            .role(Role::Tree)
            .flex()
            .flex_col()
            .text_color(rgb(t.text));
        let tab = visible
            .iter()
            .position(|(_, id, _, _, _)| Some(*id) == self.selected)
            .unwrap_or(0);
        for (i, (depth, id, label, branch, open)) in visible.into_iter().enumerate() {
            let select = self.select.clone();
            let expand = self.toggle.clone();
            let keys = expand.clone();
            let group = handles.clone();
            let active = self.selected == Some(id);
            let icon = if !branch {
                Icon::File
            } else if open {
                Icon::Down
            } else if rtl {
                Icon::Left
            } else {
                Icon::Right
            };
            let mut item = row(cx)
                .id(("node", id))
                .role(Role::TreeItem)
                .aria_level(depth + 1)
                .aria_selected(active)
                .aria_label(label.clone())
                .when(branch, |e| e.aria_expanded(open))
                .rounded(px(5.))
                .py(px(5.))
                .px(px(6.))
                .when(active, |e| {
                    e.bg(rgb(t.primary.soft)).text_color(rgb(t.primary.text))
                })
                .child(div().w(px((depth * 16) as f32)))
                .child(
                    div()
                        .id("disclosure")
                        .child(icon.svg(16.).text_color(rgb(if active {
                            t.primary.text
                        } else {
                            t.muted
                        })))
                        .when_some(expand.filter(|_| branch), |e, f| {
                            e.cursor_pointer().on_click(move |_, w, cx| {
                                cx.stop_propagation();
                                f(&id, w, cx);
                            })
                        }),
                )
                .child(div().truncate().child(label));
            if select.is_some() || keys.is_some() {
                item = interactive(item, &t)
                    .track_focus(&handles[i].clone().tab_stop(i == tab))
                    .hover(|e| e.bg(rgb(t.raised)))
                    .on_click(move |_, w, cx| {
                        if let Some(f) = &select {
                            f(&id, w, cx)
                        }
                    })
                    .on_key_down(move |ev, w, cx| {
                        let key = ev.keystroke.key.as_str();
                        let dest = match key {
                            "up" => i.saturating_sub(1),
                            "down" => (i + 1).min(group.len() - 1),
                            "home" => 0,
                            "end" => group.len() - 1,
                            "left" | "right" if branch => {
                                if ((key == "right") != rtl) != open
                                    && let Some(f) = &keys
                                {
                                    f(&id, w, cx);
                                }
                                i
                            }
                            _ => return,
                        };
                        if i != dest {
                            w.focus(&group[dest], cx);
                        }
                        cx.stop_propagation();
                    });
            }
            tree = tree.child(item);
        }
        tree
    }
}
