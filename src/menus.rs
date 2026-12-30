//! Anchored menus. Transient visibility and keyboard highlights live under the trigger's GPUI ID.
use crate::{
    Icon, Theme,
    controls::{Handler, interactive},
};
use gpui::{
    Anchor, AnyElement, App, Bounds, ElementId, Entity, FocusHandle, Pixels, Role, ScrollHandle,
    SharedString, Window, anchored, canvas, deferred, div, point, prelude::*, px, rgb,
};
use std::{cell::Cell, rc::Rc};

struct MenuState {
    open: bool,
    cursor: usize,
    trigger: FocusHandle,
    group: FocusHandle,
    bounds: Rc<Cell<Bounds<Pixels>>>,
    scroll: ScrollHandle,
}
impl MenuState {
    fn set(this: &Entity<Self>, open: bool, cursor: usize, cx: &mut App) {
        this.update(cx, |state, cx| {
            state.open = open;
            state.cursor = cursor;
            if open {
                state.scroll.scroll_to_item(cursor);
            }
            cx.notify();
        });
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Actions,
    Select,
    Grid,
    Dial,
    Content,
}

struct Menu {
    id: ElementId,
    label: SharedString,
    items: Vec<SharedString>,
    selected: Option<usize>,
    choose: Option<Handler<usize>>,
    mode: Mode,
    icons: Vec<Option<Icon>>,
    cols: u16,
    disabled: bool,
    children: Vec<AnyElement>,
}
impl Menu {
    fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, mode: Mode) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: vec![],
            selected: None,
            choose: None,
            mode,
            icons: vec![],
            cols: if mode == Mode::Grid { 3 } else { 1 },
            disabled: false,
            children: vec![],
        }
    }

    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let style = crate::Appearance::current(cx);
        let mode = self.mode;
        let select = mode == Mode::Select;
        let dial = mode == Mode::Dial;
        let custom = mode == Mode::Content;
        let n = self.items.len();
        let state = w.use_keyed_state((self.id.clone(), "popup"), cx, |w, cx| {
            let group = cx.focus_handle();
            cx.on_focus_out(&group, w, |s: &mut MenuState, _, _, cx| {
                if s.open {
                    s.open = false;
                    cx.notify();
                }
            })
            .detach();
            MenuState {
                open: false,
                cursor: 0,
                trigger: cx.focus_handle().tab_stop(true),
                group,
                bounds: Rc::new(Cell::new(Bounds::default())),
                scroll: ScrollHandle::new(),
            }
        });
        let disabled = self.disabled || (!custom && n == 0);
        let s = state.read(cx);
        let open = s.open && !disabled;
        let cursor = s.cursor.min(n.saturating_sub(1));
        let bounds = s.bounds.clone();
        let trigger = s.trigger.clone();
        let scroll = s.scroll.clone();
        let group = s.group.clone();
        let selected = self.selected.filter(|i| *i < n);
        let initial = selected.unwrap_or(0);
        let value = selected
            .map(|i| self.items[i].clone())
            .unwrap_or_else(|| self.label.clone());
        let mut button = div()
            .id("trigger")
            .relative()
            .role(if select { Role::ComboBox } else { Role::Button })
            .aria_label(self.label.clone())
            .aria_expanded(open)
            .when(select, |e| {
                e.aria_value(value.clone()).w_full().justify_between()
            })
            .flex()
            .h(px(style.control()))
            .items_center()
            .gap(px(10.))
            .px(px(13.))
            .text_size(px(style.font()))
            .rounded(px(style.radius.into()))
            .border_1()
            .border_color(rgb(if open { t.primary.solid } else { t.border }))
            .bg(rgb(t.surface))
            .text_color(rgb(if select && selected.is_none() {
                t.muted
            } else {
                t.text
            }))
            .when(dial, |e| {
                e.rounded_full()
                    .size(px(46.))
                    .px_0()
                    .justify_center()
                    .bg(rgb(t.primary.solid))
                    .text_color(rgb(t.primary.on_solid))
            })
            .when(!dial, |e| e.child(div().min_w_0().truncate().child(value)))
            .child(
                match (dial, open) {
                    (true, true) => Icon::Close,
                    (true, false) => Icon::Plus,
                    (false, true) => Icon::Up,
                    (false, false) => Icon::Down,
                }
                .svg(if dial { 22. } else { 16. })
                .text_color(rgb(if dial { t.primary.on_solid } else { t.muted })),
            )
            .child(
                canvas(
                    {
                        let bounds = bounds.clone();
                        move |b, w, _| {
                            // Placement uses the previous frame's measured bounds. Re-anchor
                            // after scrolling or resizing, without polling when stationary.
                            if bounds.replace(b) != b && open {
                                w.request_animation_frame();
                            }
                        }
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            );
        if disabled {
            button = button
                .opacity(0.5)
                .aria_description(crate::Locale::text(cx, "Disabled"));
        } else {
            let click = state.clone();
            let keys = state.clone();
            let choose = self.choose.clone();
            let cols = usize::from(self.cols);
            button = interactive(button, &t)
                .track_focus(&trigger)
                .hover(|s| s.border_color(rgb(t.primary.solid)))
                .on_click(move |event, window, cx| {
                    // Enter and Space are synthesized clicks by GPUI. A pointer click on the
                    // same trigger just toggles the panel, never commits the keyboard cursor.
                    MenuState::set(&click, !open, initial, cx);
                    if open
                        && !custom
                        && matches!(event, gpui::ClickEvent::Keyboard(_))
                        && let Some(f) = &choose
                    {
                        f(&cursor, window, cx);
                    }
                })
                .on_key_down(move |event, _, cx| {
                    if custom || event.keystroke.modifiers.modified() {
                        return;
                    }
                    let key = event.keystroke.key.as_str();
                    let last = n.saturating_sub(1);
                    let target = match key {
                        "down" if !open => initial,
                        "up" if !open => last,
                        "down" if cursor + cols >= n => 0,
                        "up" if cursor < cols => last,
                        "down" => cursor + cols,
                        "up" => cursor - cols,
                        "right" if open && cols > 1 => (cursor + 1) % n,
                        "left" if open && cols > 1 => {
                            if cursor == 0 {
                                last
                            } else {
                                cursor - 1
                            }
                        }
                        "home" if open => 0,
                        "end" if open => last,
                        _ => return,
                    };
                    cx.stop_propagation();
                    MenuState::set(&keys, true, target, cx);
                });
        }
        let escape = state.clone();
        let refocus = trigger.clone();
        let mut root = div()
            .id(self.id)
            .track_focus(&group)
            .relative()
            .when(select, |e| e.w_full())
            .on_key_down(move |event, w, cx| {
                if open && event.keystroke.key == "escape" {
                    MenuState::set(&escape, false, initial, cx);
                    w.focus(&refocus, cx);
                    cx.stop_propagation();
                }
            })
            .child(button);
        if !open {
            return root;
        }
        let target = bounds.get();
        let width = match mode {
            Mode::Grid => f32::from(self.cols) * 160.,
            Mode::Content => 288.,
            Mode::Select => f32::from(target.size.width).max(144.),
            Mode::Dial => 168.,
            _ => 220.,
        };
        let outside = state.clone();
        let mut panel = div()
            .id("choices")
            .role(if select {
                Role::ListBox
            } else if custom {
                Role::Group
            } else {
                Role::Menu
            })
            .aria_label(self.label)
            .occlude()
            .p(px(if custom { 14. } else { 6. }))
            .w(px(width).min((w.viewport_size().width - px(16.)).max(px(40.))))
            .max_h(px(320.).min(w.viewport_size().height * 0.75))
            .overflow_y_scroll()
            .track_scroll(&scroll)
            .text_color(rgb(t.text))
            .text_size(px(style.font()))
            .bg(rgb(t.surface))
            .rounded(px(10.))
            .border_1()
            .border_color(rgb(t.border))
            .shadow_lg()
            .on_mouse_down_out(move |event, _, cx| {
                if !bounds.get().contains(&event.position) {
                    MenuState::set(&outside, false, initial, cx);
                }
            });
        if mode == Mode::Grid {
            panel = panel.grid().grid_cols(self.cols).gap(px(5.));
        } else {
            panel = panel
                .flex()
                .flex_col()
                .gap(px(if custom { 10. } else { 3. }));
        }
        for (i, label) in self.items.into_iter().enumerate() {
            let f = self.choose.clone();
            let menu = state.clone();
            let focus = trigger.clone();
            let current = selected == Some(i);
            panel = panel.child(
                div()
                    .id(("option", i))
                    .role(if select {
                        Role::ListBoxOption
                    } else {
                        Role::MenuItem
                    })
                    .aria_label(label.clone())
                    .when(select, |e| e.aria_selected(current))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(8.))
                    .rounded(px(6.))
                    .px(px(11.))
                    .py(px(9.))
                    .when_some(self.icons.get(i).copied().flatten(), |e, icon| {
                        e.child(icon.svg(17.).text_color(rgb(if current {
                            t.primary.text
                        } else {
                            t.text
                        })))
                    })
                    .when(i == cursor, |e| {
                        e.aria_active_descendant().bg(rgb(t.raised))
                    })
                    .when(current, |e| e.text_color(rgb(t.primary.text)))
                    .child(div().min_w_0().flex_1().child(label))
                    .when(current, |e| {
                        e.child(Icon::Check.svg(16.).text_color(rgb(t.primary.text)))
                    })
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(t.primary.soft)).text_color(rgb(t.primary.text)))
                    .on_click(move |_, w, cx| {
                        MenuState::set(&menu, false, i, cx);
                        w.focus(&focus, cx);
                        cx.stop_propagation();
                        if let Some(f) = &f {
                            f(&i, w, cx);
                        }
                    }),
            );
        }
        let overlay = anchored()
            .anchor(if dial {
                Anchor::BottomLeft
            } else {
                Anchor::TopLeft
            })
            .attach(
                target,
                if dial {
                    Anchor::TopLeft
                } else {
                    Anchor::BottomLeft
                },
            )
            .offset(point(px(0.), px(if dial { -6. } else { 6. })))
            .snap_to_window_with_margin(px(8.))
            .child(panel.children(self.children));
        root = root.child(deferred(overlay).with_priority(20));
        root
    }
}

macro_rules! menu {
    ($name:ident,$mode:ident,$description:literal) => {
        #[doc=$description]
        #[derive(IntoElement)]
        pub struct $name(Menu);
        impl $name {
            /// Set a stable trigger ID, descriptive label and ordered choices.
            pub fn new(
                id: impl Into<ElementId>,
                label: impl Into<SharedString>,
                items: impl IntoIterator<Item = impl Into<SharedString>>,
            ) -> Self {
                let mut menu = Menu::new(id, label, Mode::$mode);
                menu.items = items.into_iter().map(Into::into).collect();
                menu.icons.resize(menu.items.len(), None);
                Self(menu)
            }
            /// Add an icon to a valid zero-based item index.
            pub fn icon(mut self, index: usize, icon: Icon) -> Self {
                if let Some(slot) = self.0.icons.get_mut(index) {
                    *slot = Some(icon);
                }
                self
            }
            /// Prevent opening or activating this menu.
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.0.disabled = disabled;
                self
            }
            /// Receive the zero-based index after a click or keyboard selection.
            pub fn on_select(
                mut self,
                f: impl Fn(&usize, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.0.choose = Some(Rc::new(f));
                self
            }
        }
        impl RenderOnce for $name {
            fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
                self.0.render(w, cx)
            }
        }
    };
}
menu!(Dropdown, Actions, "A button with a menu of commands.");
menu!(
    MegaMenu,
    Grid,
    "An anchored multi-column menu with two-dimensional keyboard navigation."
);
menu!(
    SpeedDial,
    Dial,
    "A round action trigger that opens a stack of commands above it."
);
menu!(
    Select,
    Select,
    "A controlled single-choice list with an optional initial placeholder."
);

impl MegaMenu {
    /// Use two to six columns, with three by default.
    pub fn columns(mut self, cols: u16) -> Self {
        self.0.cols = cols.clamp(2, 6);
        self
    }
}
impl Select {
    /// Mark an option as selected. Pass None or an out-of-range index to display the label.
    pub fn selected(mut self, index: Option<usize>) -> Self {
        self.0.selected = index;
        self
    }
}

/// A click-triggered, interactive panel. Escape or clicking outside closes it.
#[derive(IntoElement)]
pub struct Popover(Menu);
impl Popover {
    /// Disable the popover trigger.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.0.disabled = disabled;
        self
    }
    /// Add the contents of the panel with `.child(...)`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self(Menu::new(id, label, Mode::Content))
    }
}
impl ParentElement for Popover {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.0.children.extend(elements);
    }
}
impl RenderOnce for Popover {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        self.0.render(w, cx)
    }
}

/// A hover tooltip using GPUI's native placement and delay.
#[derive(IntoElement)]
pub struct Tooltip {
    id: ElementId,
    label: SharedString,
    child: AnyElement,
}
impl Tooltip {
    /// Wrap the trigger element with a short description.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        child: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            child: child.into_any_element(),
        }
    }
}
struct Tip(SharedString);
impl Render for Tip {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::current(cx);
        div()
            .id("tip")
            .role(Role::Tooltip)
            .aria_label(self.0.clone())
            .max_w(px(280.))
            .rounded(px(7.))
            .text_size(px(13.))
            .px(px(11.))
            .py(px(7.))
            .shadow_md()
            .bg(rgb(t.text))
            .text_color(rgb(t.surface))
            .child(self.0.clone())
    }
}
impl RenderOnce for Tooltip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .role(Role::Group)
            .aria_description(self.label.clone())
            .child(self.child)
            .tooltip(move |_, cx| cx.new(|_| Tip(self.label.clone())).into())
    }
}
