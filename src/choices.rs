//! Search and contextual menus share keyboard behavior and return source indices.
use crate::{
    Icon, Locale, SearchInput, Theme,
    controls::{Handler, interactive},
};
use gpui::{
    AnyElement, App, ElementId, MouseButton, Pixels, Point, Role, ScrollHandle, SharedString,
    Window, anchored, deferred, div, prelude::*, px, rgb,
};
use std::rc::Rc;

fn next(key: &str, index: usize, len: usize) -> Option<usize> {
    if len == 0 {
        return None;
    }
    Some(match key {
        "down" => (index + 1) % len,
        "up" => {
            if index == 0 {
                len - 1
            } else {
                index - 1
            }
        }
        "home" => 0,
        "end" => len - 1,
        _ => return None,
    })
}

fn matches(items: &[SharedString], query: &str) -> Vec<usize> {
    let query = query.trim().to_lowercase();
    items
        .iter()
        .enumerate()
        .filter(|(_, s)| query.is_empty() || s.to_lowercase().contains(&query))
        .map(|(i, _)| i)
        .collect()
}

#[derive(Default)]
struct SearchState {
    cursor: usize,
    open: bool,
    scroll: ScrollHandle,
}

/// An editable, controlled query with matching choices below the input.
/// Selecting an option returns its index in the original, unfiltered collection.
#[derive(IntoElement)]
pub struct Combobox {
    id: ElementId,
    label: SharedString,
    query: SharedString,
    items: Vec<SharedString>,
    change: Option<Handler<SharedString>>,
    select: Option<Handler<usize>>,
    disabled: bool,
    persistent: bool,
}
impl Combobox {
    /// Provide the text to show and the complete set of possible labels.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        query: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            query: query.into(),
            items: items.into_iter().map(Into::into).collect(),
            change: None,
            select: None,
            disabled: false,
            persistent: false,
        }
    }
    /// Receive query edits. Store this value and redraw to filter the results.
    pub fn on_change(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
    /// Receive a source index on click or Enter. The host decides what text to show next.
    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.select = Some(Rc::new(f));
        self
    }
    /// Disable typing and selection.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    #[cfg(feature = "desktop")]
    pub(crate) fn persistent(mut self) -> Self {
        self.persistent = true;
        self
    }
}
impl RenderOnce for Combobox {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let state = w.use_keyed_state((self.id.clone(), "options"), cx, |_, _| {
            SearchState::default()
        });
        let open = !self.disabled && (self.persistent || state.read(cx).open);
        let filtered = if open {
            matches(&self.items, &self.query)
        } else {
            vec![]
        };
        let count = filtered.len();
        let cursor = state.read(cx).cursor.min(count.saturating_sub(1));
        let scroll = state.read(cx).scroll.clone();
        let highlighted = filtered.get(cursor).copied();
        let choose = self.select.clone();
        let submit = state.clone();
        let edit = state.clone();
        let keys = state.clone();
        let outside = state.clone();
        let clicked = state.clone();
        let mut field = SearchInput::new("query", self.label.clone(), self.query)
            .autofocus(self.persistent)
            .disabled(self.disabled)
            .on_submit(move |_, w, cx| {
                if let (Some(i), Some(f)) = (highlighted, &choose) {
                    submit.update(cx, |s, cx| {
                        s.open = false;
                        cx.notify()
                    });
                    f(&i, w, cx);
                } else if !open {
                    submit.update(cx, |s, cx| {
                        s.open = true;
                        cx.notify()
                    });
                }
            });
        if let Some(f) = self.change {
            field = field.on_change(move |text, w, cx| {
                edit.update(cx, |s, cx| {
                    s.cursor = 0;
                    s.open = true;
                    s.scroll.scroll_to_item(0);
                    cx.notify();
                });
                f(text, w, cx);
            });
        }
        let mut root = div()
            .id(self.id)
            .role(Role::ComboBox)
            .aria_label(self.label.clone())
            .aria_expanded(open)
            .flex()
            .flex_col()
            .gap(px(4.))
            .w_full()
            .when(!self.disabled, |e| {
                e.on_key_down(move |ev, _, cx| {
                    if ev.keystroke.modifiers.modified() {
                        return;
                    }
                    let key = ev.keystroke.key.as_str();
                    let target = match key {
                        "escape" if open && !self.persistent => None,
                        "down" | "up" if !open => Some(0),
                        "down" | "up" if count > 0 => next(key, cursor, count),
                        _ => return,
                    };
                    keys.update(cx, |s, cx| {
                        s.open = target.is_some();
                        if let Some(i) = target {
                            s.cursor = i;
                            s.scroll.scroll_to_item(i);
                        }
                        cx.notify();
                    });
                    cx.stop_propagation();
                })
                .on_mouse_down_out(move |_, _, cx| {
                    if open && !self.persistent {
                        outside.update(cx, |s, cx| {
                            s.open = false;
                            cx.notify();
                        });
                    }
                })
            })
            .child(
                div()
                    .id("entry")
                    .when(!self.disabled, |e| {
                        e.on_mouse_down(MouseButton::Left, move |_, _, cx| {
                            clicked.update(cx, |s, cx| {
                                s.open = true;
                                cx.notify();
                            });
                        })
                    })
                    .child(field),
            );
        if open {
            let mut list = div()
                .id("suggestions")
                .role(Role::ListBox)
                .aria_label(self.label)
                .bg(rgb(t.surface))
                .rounded(px(8.))
                .border_1()
                .border_color(rgb(t.border))
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .max_h(px(210.))
                .when(count == 0, |e| {
                    e.child(div().p(px(10.)).child(Locale::text(cx, "No results")))
                });
            for (pos, i) in filtered.into_iter().enumerate() {
                let label = self.items[i].clone();
                let choose = self.select.clone();
                let state = state.clone();
                let option = div()
                    .id(("choice", i))
                    .role(Role::ListBoxOption)
                    .aria_label(label.clone())
                    .aria_selected(pos == cursor)
                    .px(px(12.))
                    .py(px(8.))
                    .text_color(rgb(t.text))
                    .when(pos == cursor, |e| {
                        e.aria_active_descendant()
                            .bg(rgb(t.primary.soft))
                            .text_color(rgb(t.primary.text))
                    })
                    .child(label);
                list = list.child(option.when_some(choose, |e, f| {
                    e.cursor_pointer()
                        .hover(|s| s.bg(rgb(t.raised)))
                        .on_click(move |_, w, cx| {
                            state.update(cx, |s, cx| {
                                s.open = false;
                                cx.notify()
                            });
                            f(&i, w, cx);
                        })
                }));
            }
            root = root.child(list);
        }
        root
    }
}

struct ContextState {
    position: Option<Point<Pixels>>,
    cursor: usize,
    focus: gpui::FocusHandle,
    scroll: ScrollHandle,
}

/// Attach a right-click or Shift+F10 action menu to a child element.
#[derive(IntoElement)]
pub struct ContextMenu {
    id: ElementId,
    label: SharedString,
    items: Vec<SharedString>,
    child: AnyElement,
    select: Option<Handler<usize>>,
    disabled: bool,
}
impl ContextMenu {
    /// Wrap a target with a named menu. Give each target its own stable ID.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
        target: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: items.into_iter().map(Into::into).collect(),
            child: target.into_any_element(),
            select: None,
            disabled: false,
        }
    }
    /// Handle a zero-based action index.
    pub fn on_select(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.select = Some(Rc::new(f));
        self
    }
    /// Keep the target visible without handling context actions.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}
impl RenderOnce for ContextMenu {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let state = w.use_keyed_state((self.id.clone(), "context"), cx, |w, cx| {
            let focus = cx.focus_handle().tab_stop(true);
            cx.on_blur(&focus, w, |s: &mut ContextState, _, cx| {
                if s.position.take().is_some() {
                    cx.notify();
                }
            })
            .detach();
            ContextState {
                focus,
                position: None,
                cursor: 0,
                scroll: ScrollHandle::new(),
            }
        });
        let n = self.items.len();
        let mut root = div()
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.label.clone())
            .child(self.child);
        let Some(select) = self.select.filter(|_| !self.disabled && n > 0) else {
            return root;
        };
        let s = state.read(cx);
        let cursor = s.cursor.min(n - 1);
        let position = s.position;
        let scroll = s.scroll.clone();
        let focus = s.focus.clone();
        let keys = state.clone();
        let click = state.clone();
        let choose = select.clone();
        root = interactive(root, &t)
            .track_focus(&focus)
            .aria_expanded(position.is_some())
            .on_mouse_down(MouseButton::Right, move |event, w, cx| {
                w.focus(&focus, cx);
                click.update(cx, |s, cx| {
                    s.position = Some(event.position);
                    s.cursor = 0;
                    s.scroll.scroll_to_item(0);
                    cx.notify();
                });
                cx.stop_propagation();
            })
            .on_key_down(move |ev, w, cx| {
                let key = ev.keystroke.key.as_str();
                if key == "f10" && ev.keystroke.modifiers.shift {
                    keys.update(cx, |s, cx| {
                        s.position = Some(w.mouse_position());
                        s.cursor = 0;
                        s.scroll.scroll_to_item(0);
                        cx.notify();
                    });
                } else if position.is_none() {
                    return;
                } else if matches!(key, "enter" | "space" | "escape") {
                    keys.update(cx, |s, cx| {
                        s.position = None;
                        cx.notify();
                    });
                    if key != "escape" {
                        choose(&cursor, w, cx);
                    }
                } else if let Some(i) = next(key, cursor, n) {
                    keys.update(cx, |s, cx| {
                        s.cursor = i;
                        s.scroll.scroll_to_item(i);
                        cx.notify();
                    });
                } else {
                    return;
                }
                w.prevent_default();
                cx.stop_propagation();
            });
        if let Some(position) = position {
            let outside = state.clone();
            let mut menu = div()
                .id("actions")
                .role(Role::Menu)
                .aria_label(self.label)
                .occlude()
                .w(px(208.).min(w.viewport_size().width))
                .max_h(w.viewport_size().height * 0.8)
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .p(px(5.))
                .rounded(px(8.))
                .shadow_lg()
                .border_1()
                .border_color(rgb(t.border))
                .bg(rgb(t.surface))
                .text_color(rgb(t.text))
                .on_mouse_down_out(move |_, _, cx| {
                    outside.update(cx, |s, cx| {
                        s.position = None;
                        cx.notify();
                    })
                });
            for (i, label) in self.items.into_iter().enumerate() {
                let state = state.clone();
                let f = select.clone();
                menu = menu.child(
                    div()
                        .id(("action", i))
                        .role(Role::MenuItem)
                        .aria_label(label.clone())
                        .flex()
                        .items_center()
                        .justify_between()
                        .px(px(9.))
                        .py(px(7.))
                        .rounded(px(4.))
                        .cursor_pointer()
                        .hover(|e| e.bg(rgb(t.raised)))
                        .child(label)
                        .when(cursor == i, |e| {
                            e.bg(rgb(t.primary.soft))
                                .text_color(rgb(t.primary.text))
                                .aria_active_descendant()
                                .child(Icon::Arrow.svg(14.).text_color(rgb(t.primary.text)))
                        })
                        .on_mouse_down(MouseButton::Left, |_, w, cx| {
                            w.prevent_default();
                            cx.stop_propagation();
                        })
                        .on_click(move |_, w, cx| {
                            state.update(cx, |s, cx| {
                                s.position = None;
                                cx.notify()
                            });
                            cx.stop_propagation();
                            f(&i, w, cx);
                        }),
                );
            }
            root = root.child(
                deferred(
                    anchored()
                        .position(position)
                        .snap_to_window_with_margin(px(6.))
                        .child(menu),
                )
                .with_priority(25),
            );
        }
        root
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn search_retains_original_indices() {
        let labels = ["Data", "Árbol", "Open", "Árbol"].map(SharedString::from);
        assert_eq!(matches(&labels, " ár "), [1, 3]);
        assert_eq!(next("up", 0, 2), Some(1));
        assert_eq!(next("down", 0, 0), None);
    }
}
