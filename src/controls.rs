//! Controls use native GPUI click synthesis for pointer, Enter and Space activation.
use crate::{Appearance, Icon, Locale, Theme, Tone};
use gpui::{
    App, BoxShadow, ClickEvent, Div, ElementId, FontWeight, Role, SharedString, Stateful, Toggled,
    Window, div, prelude::*, px, rgb,
};
use std::rc::Rc;

pub(crate) type Handler<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;

/// A consistent focus ring without changing layout or overriding application key bindings.
pub(crate) fn interactive(el: Stateful<Div>, theme: &Theme) -> Stateful<Div> {
    el.focusable()
        .tab_stop(true)
        .cursor_pointer()
        .focus_visible(|style| {
            style.shadow(vec![
                BoxShadow::new(px(0.), px(0.), rgb(theme.surface).into()).spread_radius(px(2.)),
                BoxShadow::new(px(0.), px(0.), rgb(theme.focus).into()).spread_radius(px(4.)),
            ])
        })
}

/// Overall density of a button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ControlSize {
    /// Compact 32 px control.
    Small,
    /// Default 40 px control.
    #[default]
    Medium,
    /// Roomy 48 px control.
    Large,
}

/// Visual emphasis of a [`Button`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Filled background.
    #[default]
    Solid,
    /// Tinted background.
    Soft,
    /// Colored border and text.
    Outline,
    /// Background appears on hover.
    Ghost,
}

/// A text or icon button. Loading buttons keep their label but suppress activation.
#[derive(IntoElement)]
#[must_use]
pub struct Button {
    id: ElementId,
    label: SharedString,
    tone: Tone,
    size: ControlSize,
    variant: ButtonVariant,
    pill: bool,
    disabled: bool,
    loading: bool,
    leading: Option<AnyIcon>,
    trailing: Option<AnyIcon>,
    icon_only: bool,
    appearance: Option<Appearance>,
    action: Option<Handler<ClickEvent>>,
}

// Keep custom elements at their intrinsic size and scale built-in icons with the button.
enum AnyIcon {
    Symbol(Icon),
    Custom(gpui::AnyElement),
}
impl AnyIcon {
    fn at(self, size: f32, color: u32) -> gpui::AnyElement {
        match self {
            Self::Symbol(i) => i.svg(size).text_color(rgb(color)).into_any_element(),
            Self::Custom(el) => el,
        }
    }
}

impl Button {
    /// Create a primary button with a stable element ID and accessible label.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            tone: Tone::Primary,
            size: ControlSize::Medium,
            variant: ButtonVariant::Solid,
            pill: false,
            disabled: false,
            loading: false,
            leading: None,
            trailing: None,
            icon_only: false,
            appearance: None,
            action: None,
        }
    }

    /// Create a square icon button with an accessible name.
    pub fn icon_only(id: impl Into<ElementId>, label: impl Into<SharedString>, icon: Icon) -> Self {
        Self {
            icon_only: true,
            ..Self::new(id, label).icon(icon)
        }
    }

    /// Override palette, typography and metrics for this button only.
    pub fn appearance(mut self, style: Appearance) -> Self {
        self.appearance = Some(style);
        self
    }
    /// Set the semantic color.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Select solid, soft, outline or ghost styling.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }
    /// Set the button height, padding and icon scale.
    pub fn size(mut self, size: ControlSize) -> Self {
        self.size = size;
        self
    }
    /// Round both ends of the button.
    pub fn pill(mut self) -> Self {
        self.pill = true;
        self
    }
    /// Remove the action and the button's tab stop for this render.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Replace the leading icon with a spinner and suppress activation while busy.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }
    /// Place a built-in icon before the text.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.leading = Some(AnyIcon::Symbol(icon));
        self
    }
    /// Supply a custom GPUI element before the label, replacing any leading icon.
    pub fn leading(mut self, element: impl IntoElement) -> Self {
        self.leading = Some(AnyIcon::Custom(element.into_any_element()));
        self
    }
    /// Supply a custom element after the label. Ignored for icon-only buttons.
    pub fn trailing(mut self, element: impl IntoElement) -> Self {
        self.trailing = Some(AnyIcon::Custom(element.into_any_element()));
        self
    }
    /// Handle native click events. A GPUI `cx.listener(...)` can be passed directly.
    pub fn on_click(
        mut self,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(Rc::new(action));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = self.appearance.unwrap_or_else(|| Appearance::current(cx));
        let theme = style.theme(cx);
        let c = theme.swatch(self.tone);
        let (height, padding, font, icon) = match self.size {
            ControlSize::Small => (32., 12., 13., 16.),
            ControlSize::Medium => (40., 16., 14., 18.),
            ControlSize::Large => (48., 20., 16., 20.),
        };
        let height = height + style.control() - 40.;
        let font = font + style.font() - 14.;
        let mut el = div()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .flex()
            .flex_none()
            .gap(px(style.gap.into()))
            .when_some(style.font_family, |e, name| e.font_family(name))
            .when(style.shadow && self.variant == ButtonVariant::Solid, |e| {
                e.shadow_sm()
            })
            .when(Locale::is_rtl(cx), |e| e.flex_row_reverse())
            .justify_center()
            .items_center()
            .h(px(height))
            .whitespace_nowrap()
            .text_size(px(font))
            .font_weight(FontWeight::SEMIBOLD)
            .rounded(px(style.radius.into()))
            .when(self.pill, |el| el.rounded_full())
            .when(self.icon_only, |el| el.w(px(height)))
            .when(!self.icon_only, |el| el.px(px(padding)));
        let hover = match self.variant {
            ButtonVariant::Solid => {
                el = el.bg(rgb(c.solid)).text_color(rgb(c.on_solid));
                c.hover
            }
            ButtonVariant::Soft => {
                el = el.bg(rgb(c.soft)).text_color(rgb(c.text));
                c.border
            }
            ButtonVariant::Outline => {
                let border = if self.tone == Tone::Neutral {
                    c.border
                } else {
                    c.text
                };
                el = el
                    .border_1()
                    .border_color(rgb(border))
                    .text_color(rgb(c.text));
                c.soft
            }
            ButtonVariant::Ghost => {
                el = el.text_color(rgb(c.text));
                c.soft
            }
        };
        if self.disabled || self.loading {
            el = el
                .opacity(if self.loading { 0.8 } else { 0.48 })
                .aria_description(Locale::text(
                    cx,
                    if self.loading { "Loading" } else { "Disabled" },
                ));
        } else if let Some(action) = self.action {
            el = interactive(el, &theme)
                .hover(|s| s.bg(rgb(hover)))
                .active(|s| s.opacity(0.84))
                .on_click(move |event, window, cx| action(event, window, cx));
        }
        // GPUI's raw SVG path checks its own foreground before issuing a draw.
        let foreground = if self.variant == ButtonVariant::Solid {
            c.on_solid
        } else {
            c.text
        };
        if self.loading {
            el = el.child(crate::feedback::ring(icon).text_color(rgb(foreground)));
        } else if let Some(item) = self.leading {
            el = el.child(item.at(icon, foreground));
        }
        if !self.icon_only {
            el = el.child(self.label);
            if let Some(item) = self.trailing {
                el = el.child(item.at(icon, foreground));
            }
        }
        el
    }
}

/// The shared model keeps keyboard handling and label hit targets identical.
struct Choice {
    id: ElementId,
    label: SharedString,
    checked: bool,
    disabled: bool,
    tone: Tone,
    change: Option<Handler<bool>>,
}

macro_rules! choice {
    ($name:ident, $role:ident, $doc:literal) => {
        #[doc = $doc]
        #[derive(IntoElement)]
        #[must_use]
        pub struct $name(Choice);

        impl $name {
            /// Use the current value from your view. Clicking the label also activates the control.
            pub fn new(
                id: impl Into<ElementId>,
                label: impl Into<SharedString>,
                checked: bool,
            ) -> Self {
                Self(Choice {
                    id: id.into(),
                    label: label.into(),
                    checked,
                    disabled: false,
                    tone: Tone::Primary,
                    change: None,
                })
            }
            /// Apply a semantic accent to the selected state.
            pub fn tone(mut self, tone: Tone) -> Self {
                self.0.tone = tone;
                self
            }
            /// Suppress pointer and keyboard activation while disabled.
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.0.disabled = disabled;
                self
            }
            /// Receive the proposed value. Store it in your view and call `cx.notify()`.
            pub fn on_change(
                mut self,
                handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.0.change = Some(Rc::new(handler));
                self
            }
        }
        impl RenderOnce for $name {
            fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
                self.0.render(Role::$role, cx)
            }
        }
    };
}

choice!(
    Checkbox,
    CheckBox,
    "A controlled two-state checkbox with a clickable label."
);
choice!(
    Toggle,
    Switch,
    "A controlled on/off switch with a movable thumb."
);
choice!(
    Radio,
    RadioButton,
    "A controlled radio option. Store one selected value in the parent for the group. Selecting the current option is a no-op."
);

impl Choice {
    fn render(self, role: Role, cx: &App) -> Stateful<Div> {
        let style = Appearance::current(cx);
        let t = style.theme(cx);
        let c = t.swatch(self.tone);
        let mut el = div()
            .id(self.id)
            .role(role)
            .aria_label(self.label.clone())
            .aria_toggled(if self.checked {
                Toggled::True
            } else {
                Toggled::False
            })
            .rounded(px(4.))
            .flex()
            .items_center()
            .when(Locale::is_rtl(cx), |e| e.flex_row_reverse())
            .gap(px(f32::from(style.gap) + 2.))
            .text_size(px(style.font()))
            .text_color(rgb(t.text))
            .font_weight(FontWeight::MEDIUM);
        let checked = self.checked;
        let color = if checked { c.solid } else { t.track };
        let mark = div().flex().flex_none().items_center();
        let mark = match role {
            Role::Switch => mark
                .w(px(40.))
                .h(px(22.))
                .px(px(3.))
                .rounded_full()
                .bg(rgb(color))
                .when(checked, |e| e.justify_end())
                .child(
                    div()
                        .size(px(16.))
                        .bg(rgb(c.on_solid))
                        .rounded_full()
                        .shadow_sm(),
                ),
            Role::RadioButton => mark
                .size(px(18.))
                .justify_center()
                .border_2()
                .border_color(rgb(color))
                .bg(rgb(t.surface))
                .rounded_full()
                .when(checked, |e| {
                    e.child(div().size(px(10.)).rounded_full().bg(rgb(c.solid)))
                }),
            _ => mark
                .size(px(18.))
                .justify_center()
                .border_1()
                .border_color(rgb(color))
                .rounded(px(5.))
                .bg(rgb(if checked { c.solid } else { t.surface }))
                .when(checked, |e| {
                    e.child(Icon::Check.svg(15.).text_color(rgb(c.on_solid)))
                }),
        };
        if self.disabled {
            el = el
                .opacity(0.48)
                .aria_description(crate::Locale::text(cx, "Disabled"));
        } else if let Some(handler) = self.change {
            el = interactive(el, &t)
                .hover(|s| s.text_color(rgb(c.text)))
                .on_click(move |_, window, cx| {
                    if role != Role::RadioButton || !checked {
                        handler(&!checked, window, cx);
                    }
                });
        }
        el.child(mark).child(self.label)
    }
}
