//! Simple layout primitives and controlled choice fields.
use crate::{
    Appearance, Button, ButtonVariant, Checkbox, ControlSize, Icon, InputField, Locale, Popover,
    Theme, Tone,
    controls::{Handler, interactive},
};
use gpui::{AnyElement, App, Div, ElementId, Role, SharedString, Window, div, prelude::*, px, rgb};
use std::rc::Rc;

/// A horizontal rule, optionally interrupted by a caption.
#[derive(Default, IntoElement)]
pub struct Divider(Option<SharedString>);
impl Divider {
    /// Create an unlabelled horizontal rule.
    pub fn new() -> Self {
        Self::default()
    }
    /// Center the given text between the two sides of the rule.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.0 = Some(label.into());
        self
    }
}
impl RenderOnce for Divider {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let line = || div().flex_1().h(px(1.)).bg(rgb(t.border));
        div()
            .w_full()
            .flex()
            .items_center()
            .gap(px(10.))
            .text_color(rgb(t.muted))
            .text_size(px(12.))
            .child(line())
            .when_some(self.0, |e, label| e.child(label).child(line()))
    }
}

/// A vertical separator between tools in a horizontal row.
#[derive(IntoElement)]
pub struct Separator(f32);
impl Default for Separator {
    fn default() -> Self {
        Self(24.)
    }
}
impl Separator {
    /// Create a 24 pixel vertical rule.
    pub fn new() -> Self {
        Self::default()
    }
    /// Choose the length of the rule in logical pixels.
    pub fn height(mut self, pixels: f32) -> Self {
        self.0 = pixels.max(1.);
        self
    }
}
impl RenderOnce for Separator {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .w(px(1.))
            .h(px(self.0))
            .flex_none()
            .bg(rgb(Theme::current(cx).border))
    }
}

/// A clipped, vertically scrollable column with stable scroll state.
#[derive(IntoElement)]
pub struct ScrollArea {
    id: ElementId,
    height: f32,
    children: Vec<AnyElement>,
    handle: Option<gpui::ScrollHandle>,
}
impl ScrollArea {
    /// Give the viewport an ID and a height in logical pixels.
    pub fn new(id: impl Into<ElementId>, height: f32) -> Self {
        Self {
            id: id.into(),
            height: height.max(1.),
            children: Vec::new(),
            handle: None,
        }
    }
    /// Attach a persistent handle for programmatic scrolling.
    pub fn track_scroll(mut self, handle: &gpui::ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}
impl ParentElement for ScrollArea {
    fn extend(&mut self, items: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(items)
    }
}
impl RenderOnce for ScrollArea {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .role(Role::ScrollView)
            .h(px(self.height))
            .w_full()
            .flex_none()
            .overflow_y_scroll()
            .when_some(self.handle, |e, h| e.track_scroll(&h))
            .child(div().flex().flex_col().children(self.children))
    }
}

pub(crate) fn row(cx: &App) -> Div {
    let style = Appearance::current(cx);
    div()
        .flex()
        .items_center()
        .gap(px(style.gap.into()))
        .text_size(px(style.font()))
        .when(Locale::is_rtl(cx), |e| e.flex_row_reverse())
        .when_some(style.font_family, |e, name| e.font_family(name))
}

/// A bounded palette of accessible RGB swatches with a visible selection indicator.
#[derive(IntoElement)]
pub struct ColorPicker {
    id: ElementId,
    label: SharedString,
    value: u32,
    colors: Vec<u32>,
    change: Option<Handler<u32>>,
    disabled: bool,
}
impl ColorPicker {
    /// Accept a 24-bit RGB value. The default palette has eight swatches.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, value: u32) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: value & 0xffffff,
            colors: vec![
                0x1a56db, 0x047857, 0x92400e, 0xc81e1e, 0x6c2bd9, 0x111928, 0x64748b, 0xffffff,
            ],
            change: None,
            disabled: false,
        }
    }
    /// Provide your own palette. Higher bits are ignored.
    pub fn colors(mut self, colors: impl IntoIterator<Item = u32>) -> Self {
        self.colors = colors.into_iter().map(|c| c & 0xffffff).collect();
        self
    }
    /// Prevent changes.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Receive the selected color as 0xRRGGBB.
    pub fn on_change(mut self, f: impl Fn(&u32, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for ColorPicker {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let mut panel = row(cx)
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.label)
            .flex_wrap();
        for (i, c) in self.colors.into_iter().enumerate() {
            let selected = self.value == c;
            let label = format!("#{c:06X}");
            let contrast = if (c >> 16) * 299 + ((c >> 8) & 255) * 587 + (c & 255) * 114 > 140000 {
                0
            } else {
                0xffffff
            };
            let mut swatch = div()
                .id(("color", i))
                .role(Role::Button)
                .aria_label(label)
                .aria_selected(selected)
                .flex()
                .items_center()
                .justify_center()
                .size(px(32.))
                .rounded_full()
                .border_1()
                .border_color(rgb(t.track))
                .bg(rgb(c))
                .text_color(rgb(contrast))
                .when(selected, |e| {
                    e.child(Icon::Check.svg(18.).text_color(rgb(contrast)))
                });
            if !self.disabled
                && let Some(f) = self.change.clone()
            {
                swatch = interactive(swatch, &t)
                    .hover(|s| s.border_color(rgb(t.text)))
                    .on_click(move |_, w, cx| f(&c, w, cx));
            }
            panel = panel.child(swatch);
        }
        panel.when(self.disabled, |e| e.opacity(0.5))
    }
}

/// A popover of independent choices. Checked indices are returned in display order.
#[derive(IntoElement)]
pub struct MultiSelect {
    id: ElementId,
    label: SharedString,
    items: Vec<SharedString>,
    selected: Vec<usize>,
    change: Option<Handler<Vec<usize>>>,
    disabled: bool,
}
impl MultiSelect {
    /// Create a labelled list of available options.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: items.into_iter().map(Into::into).collect(),
            selected: vec![],
            change: None,
            disabled: false,
        }
    }
    /// Provide the current selection. Ignore duplicate or out-of-bounds indices.
    pub fn selected(mut self, indices: impl IntoIterator<Item = usize>) -> Self {
        self.selected = indices
            .into_iter()
            .filter(|i| *i < self.items.len())
            .collect();
        self.selected.sort_unstable();
        self.selected.dedup();
        self
    }
    /// Prevent opening this popover.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Receive a proposed replacement selection.
    pub fn on_change(mut self, f: impl Fn(&Vec<usize>, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for MultiSelect {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let caption = format!("{} ({})", self.label, self.selected.len());
        let mut popup = Popover::new(self.id, caption)
            .disabled(self.disabled || self.items.is_empty() || self.change.is_none());
        let selected = Rc::new(self.selected);
        for (i, item) in self.items.into_iter().enumerate() {
            let current = selected.clone();
            let f = self.change.clone();
            popup = popup.child(
                Checkbox::new(("item", i), item, current.binary_search(&i).is_ok()).on_change(
                    move |enabled, w, cx| {
                        let mut next = (*current).clone();
                        match (enabled, next.binary_search(&i)) {
                            (true, Err(pos)) => next.insert(pos, i),
                            (false, Ok(pos)) => {
                                next.remove(pos);
                            }
                            _ => return,
                        }
                        if let Some(f) = &f {
                            f(&next, w, cx);
                        }
                    },
                ),
            );
        }
        popup
    }
}

/// A controlled collection of tags with a transient text draft. Enter adds a tag.
#[derive(IntoElement)]
pub struct TagInput {
    id: ElementId,
    label: SharedString,
    tags: Vec<SharedString>,
    change: Option<Handler<Vec<SharedString>>>,
    disabled: bool,
}
impl TagInput {
    /// Use a stable ID so unfinished edits survive a parent redraw.
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        tags: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            tags: tags.into_iter().map(Into::into).collect(),
            change: None,
            disabled: false,
        }
    }
    /// Disable both entry and removal.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Receive the complete list after a removal or a nonempty, unique addition.
    pub fn on_change(
        mut self,
        f: impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.change = Some(Rc::new(f));
        self
    }
}
impl RenderOnce for TagInput {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let draft = w.use_keyed_state((self.id.clone(), "draft"), cx, |_, _| {
            SharedString::default()
        });
        let tags = Rc::new(self.tags);
        let disabled = self.disabled || self.change.is_none();
        let mut chips = row(cx).flex_wrap();
        for (i, tag) in tags.iter().enumerate() {
            let f = self.change.clone();
            let values = tags.clone();
            chips = chips.child(
                Button::new(("tag", i), tag.clone())
                    .trailing(
                        Icon::Close
                            .svg(14.)
                            .text_color(rgb(Theme::current(cx).neutral.text)),
                    )
                    .size(ControlSize::Small)
                    .tone(Tone::Neutral)
                    .variant(ButtonVariant::Soft)
                    .disabled(disabled)
                    .on_click(move |_, w, cx| {
                        let mut next = (*values).clone();
                        next.remove(i);
                        if let Some(f) = &f {
                            f(&next, w, cx);
                        }
                    }),
            );
        }
        let edit = draft.clone();
        let entry = InputField::new("entry", self.label, draft.read(cx).clone())
            .disabled(disabled)
            .on_change(move |s, _, cx| {
                edit.update(cx, |d, cx| {
                    *d = s.clone();
                    cx.notify();
                })
            })
            .on_submit(move |s, w, cx| {
                let s = s.trim();
                if s.is_empty() || tags.iter().any(|tag| tag.as_ref() == s) {
                    return;
                }
                let mut next = (*tags).clone();
                next.push(s.to_owned().into());
                if let Some(f) = &self.change {
                    f(&next, w, cx);
                }
                draft.update(cx, |d, cx| {
                    *d = SharedString::default();
                    cx.notify();
                });
            });
        div()
            .id(self.id)
            .flex()
            .flex_col()
            .gap(px(6.))
            .child(entry)
            .child(chips)
    }
}
