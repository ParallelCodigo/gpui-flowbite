//! Navigation patterns with a shared, zero-based selection model.
use crate::{
    Button, ButtonVariant, Icon, Theme, Tone,
    controls::{Handler, interactive},
};
use gpui::{
    AnyElement, App, Div, ElementId, FontWeight, Role, SharedString, Window, div, prelude::*, px,
    rgb,
};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Layout {
    Buttons,
    List,
    Top,
    Bottom,
    Side,
    Steps,
}

struct Item {
    label: SharedString,
    icon: Option<Icon>,
    disabled: bool,
}
struct Group {
    id: ElementId,
    items: Vec<Item>,
    selected: usize,
    change: Option<Handler<usize>>,
    heading: Option<SharedString>,
}
impl Group {
    fn build(self, layout: Layout, cx: &App) -> impl IntoElement {
        let style = crate::Appearance::current(cx);
        let t = style.theme(cx);
        let vertical = matches!(layout, Layout::List | Layout::Side);
        let joined = matches!(layout, Layout::List | Layout::Buttons);
        let count = self.items.len();
        let role = match layout {
            Layout::Buttons => Role::Group,
            Layout::List => Role::List,
            _ => Role::Navigation,
        };
        let mut bar = div()
            .id(self.id)
            .role(role)
            .flex()
            .bg(rgb(t.surface))
            .text_color(rgb(t.text))
            .text_size(px(style.font()))
            .font_weight(FontWeight::MEDIUM)
            .when(layout != Layout::Buttons, |e| e.w_full())
            .when(vertical, |e| e.flex_col())
            .when(!vertical, |e| e.items_center())
            .when(!vertical && crate::Locale::is_rtl(cx), |e| {
                e.flex_row_reverse()
            })
            .when(joined, |e| {
                e.rounded(px(9.)).border_1().border_color(rgb(t.border))
            })
            .when(!joined, |e| e.gap(px(6.)).p(px(8.)))
            .when(layout == Layout::Bottom, |e| {
                e.border_t_1().border_color(rgb(t.border))
            })
            .when(layout == Layout::Top, |e| {
                e.flex_wrap().border_b_1().border_color(rgb(t.border))
            })
            .when_some(self.heading, |e, heading| {
                e.aria_label(heading.clone()).child(
                    div()
                        .px(px(10.))
                        .py(px(8.))
                        .font_weight(FontWeight::BOLD)
                        .text_size(px(16.))
                        .child(heading),
                )
            });
        for (i, item) in self.items.into_iter().enumerate() {
            let active = i == self.selected;
            let mut link = div()
                .id(("destination", i))
                .role(Role::Button)
                .aria_selected(active)
                .aria_label(item.label.clone())
                .aria_position_in_set(i + 1)
                .aria_size_of_set(count)
                .flex()
                .items_center()
                .gap(px(7.))
                .px(px(12.))
                .py(px(10.))
                .when(!joined, |e| e.rounded(px(7.)))
                .when(layout == Layout::List && i > 0, |e| {
                    e.border_t_1().border_color(rgb(t.border))
                })
                .when(layout == Layout::Buttons && i > 0, |e| {
                    e.border_l_1().border_color(rgb(t.border))
                })
                .when(layout == Layout::List && i == 0, |e| e.rounded_t(px(8.)))
                .when(layout == Layout::List && i + 1 == count, |e| {
                    e.rounded_b(px(8.))
                })
                .when(layout == Layout::Buttons && i == 0, |e| e.rounded_l(px(8.)))
                .when(layout == Layout::Buttons && i + 1 == count, |e| {
                    e.rounded_r(px(8.))
                })
                .when(layout == Layout::Bottom, |e| {
                    e.flex_col().flex_1().text_size(px(12.)).gap(px(4.))
                })
                .when(active, |e| {
                    e.text_color(rgb(t.primary.text))
                        .font_weight(FontWeight::SEMIBOLD)
                        .when(layout != Layout::Steps, |e| e.bg(rgb(t.primary.soft)))
                })
                .when(!active && !joined, |e| e.text_color(rgb(t.muted)));
            if layout == Layout::Steps {
                let past = i < self.selected && self.selected < count;
                link = link.child(
                    div()
                        .size(px(26.))
                        .flex_none()
                        .flex()
                        .justify_center()
                        .items_center()
                        .rounded_full()
                        .bg(rgb(if active {
                            t.primary.solid
                        } else if past {
                            t.success.soft
                        } else {
                            t.raised
                        }))
                        .text_color(rgb(if active {
                            t.primary.on_solid
                        } else if past {
                            t.success.text
                        } else {
                            t.muted
                        }))
                        .when(past, |e| {
                            e.child(Icon::Check.svg(16.).text_color(rgb(t.success.text)))
                        })
                        .when(!past, |e| e.child((i + 1).to_string())),
                );
                if i > 0 {
                    bar = bar.child(div().flex_1().h(px(2.)).bg(rgb(
                        if i <= self.selected && self.selected < count {
                            t.primary.solid
                        } else {
                            t.border
                        },
                    )));
                }
            }
            if let Some(icon) = item.icon {
                link = link.child(icon.svg(18.).text_color(rgb(if active {
                    t.primary.text
                } else if joined {
                    t.text
                } else {
                    t.muted
                })));
            }
            if item.disabled {
                link = link
                    .opacity(0.45)
                    .aria_description(crate::Locale::text(cx, "Disabled"));
            } else if let Some(f) = self.change.clone() {
                link = interactive(link, &t)
                    .hover(|s| s.bg(rgb(if active { t.primary.soft } else { t.raised })))
                    .on_click(move |_, w, cx| f(&i, w, cx));
            }
            bar = bar.child(link.child(item.label));
        }
        bar
    }
}

// These controls have the same selection API but deliberately different geometry and semantics.
macro_rules! navigation {
    ($name:ident, $style:ident, $about:literal) => {
        #[doc=$about]
        #[derive(IntoElement)]
        pub struct $name(Group);
        impl $name {
            /// Supply ordered labels and a zero-based active index. An out-of-range index selects nothing.
            pub fn new(
                id: impl Into<ElementId>,
                labels: impl IntoIterator<Item = impl Into<SharedString>>,
                selected: usize,
            ) -> Self {
                Self(Group {
                    id: id.into(),
                    selected,
                    change: None,
                    heading: None,
                    items: labels
                        .into_iter()
                        .map(|s| Item {
                            label: s.into(),
                            icon: None,
                            disabled: false,
                        })
                        .collect(),
                })
            }
            /// Add a symbol to an existing item. An unknown index is ignored.
            pub fn icon(mut self, index: usize, icon: Icon) -> Self {
                if let Some(item) = self.0.items.get_mut(index) {
                    item.icon = Some(icon);
                }
                self
            }
            /// Prevent activation at the given index.
            pub fn disable(mut self, index: usize) -> Self {
                if let Some(item) = self.0.items.get_mut(index) {
                    item.disabled = true;
                }
                self
            }
            /// Receive the index of an activated, enabled item.
            pub fn on_change(
                mut self,
                f: impl Fn(&usize, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.0.change = Some(Rc::new(f));
                self
            }
        }
        impl RenderOnce for $name {
            fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
                self.0.build(Layout::$style, cx)
            }
        }
    };
}
navigation!(
    ButtonGroup,
    Buttons,
    "A joined row of buttons with a selected segment."
);
navigation!(
    ListGroup,
    List,
    "A bordered list with separators and full-row hit targets."
);
navigation!(
    Navbar,
    Top,
    "A wrapping top navigation bar with an optional brand."
);
navigation!(
    BottomNavigation,
    Bottom,
    "An equal-width bottom navigation rail with icons above the labels."
);
navigation!(
    Sidebar,
    Side,
    "A vertical navigation panel with an optional section heading."
);
navigation!(
    Stepper,
    Steps,
    "A numbered sequence with connectors, completed markers and optional jump actions."
);

impl Navbar {
    /// Add a leading brand label.
    pub fn brand(mut self, label: impl Into<SharedString>) -> Self {
        self.0.heading = Some(label.into());
        self
    }
}
impl Sidebar {
    /// Add a heading above the links.
    pub fn heading(mut self, label: impl Into<SharedString>) -> Self {
        self.0.heading = Some(label.into());
        self
    }
}

/// A controlled slideshow for arbitrary GPUI content. Only the active child is mounted.
#[derive(IntoElement)]
pub struct Carousel {
    id: ElementId,
    index: usize,
    slides: Vec<AnyElement>,
    change: Option<Handler<usize>>,
    looped: bool,
}
impl Carousel {
    /// Add slides with `.child(...)`. The current index is clamped to the last slide.
    pub fn new(id: impl Into<ElementId>, index: usize) -> Self {
        Self {
            id: id.into(),
            index,
            slides: vec![],
            change: None,
            looped: true,
        }
    }
    /// Wrap at each end by default. Set to false for disabled end controls.
    pub fn looped(mut self, enabled: bool) -> Self {
        self.looped = enabled;
        self
    }
    /// Receive a zero-based destination after an arrow or progress dot is activated.
    pub fn on_change(mut self, f: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl ParentElement for Carousel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.slides.extend(elements);
    }
}
impl RenderOnce for Carousel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let rtl = crate::Locale::is_rtl(cx);
        let n = self.slides.len();
        let index = self.index.min(n.saturating_sub(1));
        let mut root = div()
            .id(self.id)
            .role(Role::Region)
            .aria_label(crate::Locale::text(cx, "Slideshow"))
            .flex()
            .flex_col()
            .gap(px(10.))
            .w_full();
        let Some(slide) = self.slides.into_iter().nth(index) else {
            return root;
        };
        root = root.child(
            div()
                .id(("slide", index))
                .role(Role::Group)
                .aria_label(format!(
                    "{} {} {} {n}",
                    crate::Locale::text(cx, "Slide"),
                    index + 1,
                    crate::Locale::text(cx, "of")
                ))
                .w_full()
                .overflow_hidden()
                .rounded(px(12.))
                .child(slide),
        );
        let Some(handler) = self.change.filter(|_| n > 1) else {
            return root;
        };
        let previous = if index > 0 {
            index - 1
        } else if self.looped {
            n - 1
        } else {
            index
        };
        let next = if index + 1 < n {
            index + 1
        } else if self.looped {
            0
        } else {
            index
        };
        let arrow = |name: &'static str, icon: Icon, target: usize| {
            let f = handler.clone();
            Button::icon_only(name, crate::Locale::text(cx, name), icon)
                .variant(ButtonVariant::Outline)
                .tone(Tone::Neutral)
                .pill()
                .disabled(target == index)
                .on_click(move |_, w, cx| f(&target, w, cx))
        };
        let indicators: Div = if n <= 10 {
            div().flex().items_center().children((0..n).map(|i| {
                let f = handler.clone();
                interactive(
                    div()
                        .id(("dot", i))
                        .role(Role::Button)
                        .aria_label(format!(
                            "{} {}",
                            crate::Locale::text(cx, "Show slide"),
                            i + 1
                        ))
                        .aria_selected(i == index)
                        .p(px(6.))
                        .rounded_full(),
                    &t,
                )
                .on_click(move |_, w, cx| f(&i, w, cx))
                .child(div().rounded_full().size(px(9.)).bg(rgb(if index == i {
                    t.primary.solid
                } else {
                    t.track
                })))
            }))
        } else {
            div()
                .text_color(rgb(t.muted))
                .text_size(px(14.))
                .child(format!("{} / {n}", index + 1))
        };
        root.child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .when(rtl, |e| e.flex_row_reverse())
                .child(arrow(
                    "Previous",
                    if rtl { Icon::Right } else { Icon::Left },
                    previous,
                ))
                .child(indicators)
                .child(arrow(
                    "Next",
                    if rtl { Icon::Left } else { Icon::Right },
                    next,
                )),
        )
        .on_key_down(move |ev, w, cx| {
            if ev.keystroke.modifiers.modified() {
                return;
            }
            let target = match ev.keystroke.key.as_str() {
                "left" => {
                    if rtl {
                        next
                    } else {
                        previous
                    }
                }
                "right" => {
                    if rtl {
                        previous
                    } else {
                        next
                    }
                }
                _ => return,
            };
            cx.stop_propagation();
            if target != index {
                handler(&target, w, cx);
            }
        })
    }
}
