//! Containers, short labels, identity and placeholder content.
use crate::{Theme, Tone};
use gpui::{AnyElement, App, FontWeight, SharedString, Window, div, prelude::*, px, rgb};
use unicode_segmentation::UnicodeSegmentation;

/// A rounded surface that accepts arbitrary children via [`ParentElement`].
#[derive(IntoElement)]
#[must_use]
pub struct Card {
    children: Vec<AnyElement>,
    padding: Option<f32>,
    gap: Option<f32>,
    appearance: Option<crate::Appearance>,
    shadow: bool,
}
impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}
impl Card {
    /// Create a full-width column with a subtle border and 20 px of padding.
    pub fn new() -> Self {
        Self {
            children: Vec::new(),
            padding: None,
            gap: None,
            appearance: None,
            shadow: false,
        }
    }
    /// Use local metrics and palette on the card surface.
    pub fn appearance(mut self, style: crate::Appearance) -> Self {
        self.appearance = Some(style);
        self
    }
    /// Set inner padding in logical pixels.
    pub fn padding(mut self, pixels: f32) -> Self {
        self.padding = Some(pixels.max(0.));
        self
    }
    /// Set the vertical space between children in pixels.
    pub fn gap(mut self, pixels: f32) -> Self {
        self.gap = Some(pixels.max(0.));
        self
    }
    /// Add a small elevation shadow.
    pub fn shadow(mut self) -> Self {
        self.shadow = true;
        self
    }
}
impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}
impl RenderOnce for Card {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let style = self
            .appearance
            .unwrap_or_else(|| crate::Appearance::current(cx));
        let t = style.theme(cx);
        div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(self.gap.unwrap_or(6. + f32::from(style.gap))))
            .p(px(self.padding.unwrap_or(style.padding.into())))
            .text_size(px(style.font()))
            .when_some(style.font_family, |e, name| e.font_family(name))
            .rounded(px(f32::from(style.radius) * 1.5))
            .border_1()
            .border_color(rgb(t.border))
            .bg(rgb(t.surface))
            .text_color(rgb(t.text))
            .when(style.shadow || self.shadow, |el| el.shadow_sm())
            .children(self.children)
    }
}

/// A compact status label with optional leading dot and pill shape.
#[derive(IntoElement)]
#[must_use]
pub struct Badge {
    text: SharedString,
    tone: Tone,
    pill: bool,
    dot: bool,
}
impl Badge {
    /// Create a soft primary badge.
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            tone: Tone::Primary,
            pill: false,
            dot: false,
        }
    }
    /// Set the badge colors.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Round the ends.
    pub fn pill(mut self) -> Self {
        self.pill = true;
        self
    }
    /// Add a dot in the accent color.
    pub fn dot(mut self) -> Self {
        self.dot = true;
        self
    }
}
impl RenderOnce for Badge {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(cx).swatch(self.tone);
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.))
            .px(px(9.))
            .py(px(3.))
            .text_size(px(12.))
            .line_height(px(18.))
            .font_weight(FontWeight::SEMIBOLD)
            .whitespace_nowrap()
            .rounded(px(5.))
            .when(self.pill, |el| el.rounded_full())
            .bg(rgb(c.soft))
            .text_color(rgb(c.text))
            .when(self.dot, |el| {
                el.child(div().size(px(6.)).bg(rgb(c.solid)).rounded_full())
            })
            .child(self.text)
    }
}

/// An initials avatar with an optional presence indicator.
#[derive(IntoElement)]
#[must_use]
pub struct Avatar {
    initials: SharedString,
    tone: Tone,
    status: Option<Tone>,
    size: f32,
}
impl Avatar {
    /// Take the first grapheme of the first and last words, or a question mark for a blank name.
    pub fn new(name: impl AsRef<str>) -> Self {
        let mut words = name.as_ref().split_whitespace();
        let first = words.next().unwrap_or("?");
        let initials = [Some(first), words.next_back()]
            .into_iter()
            .flatten()
            .filter_map(|word| word.graphemes(true).next())
            .collect::<String>()
            .to_uppercase();
        Self {
            initials: initials.into(),
            tone: Tone::Primary,
            status: None,
            size: 40.,
        }
    }
    /// Access the derived initials for display elsewhere.
    pub fn initials(&self) -> &str {
        self.initials.as_ref()
    }
    /// Choose the background and text palette.
    pub fn tone(mut self, tone: Tone) -> Self {
        self.tone = tone;
        self
    }
    /// Add a small presence dot at the lower right.
    pub fn status(mut self, status: Tone) -> Self {
        self.status = Some(status);
        self
    }
    /// Set the diameter, constrained to 20–160 logical pixels.
    pub fn diameter(mut self, size: u16) -> Self {
        self.size = size.clamp(20, 160).into();
        self
    }
}
impl RenderOnce for Avatar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        let c = t.swatch(self.tone);
        div()
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded_full()
            .size(px(self.size))
            .bg(rgb(c.soft))
            .text_color(rgb(c.text))
            .text_size(px(self.size * 0.35))
            .font_weight(FontWeight::SEMIBOLD)
            .child(self.initials)
            .when_some(self.status, |el, tone| {
                el.child(
                    div()
                        .absolute()
                        .right_0()
                        .bottom_0()
                        .size(px(self.size * 0.31))
                        .rounded_full()
                        .bg(rgb(t.swatch(tone).solid))
                        .border_2()
                        .border_color(rgb(t.surface)),
                )
            })
    }
}

/// A noninteractive keyboard key label. It does not register a key binding.
#[derive(IntoElement)]
#[must_use]
pub struct Kbd(SharedString);
impl Kbd {
    /// Show a shortcut key such as "Tab" or "Ctrl".
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self(label.into())
    }
}
impl RenderOnce for Kbd {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(cx);
        div()
            .flex_none()
            .text_size(px(12.))
            .font_weight(FontWeight::MEDIUM)
            .rounded(px(5.))
            .border_1()
            .border_b_2()
            .border_color(rgb(t.border))
            .bg(rgb(t.raised))
            .text_color(rgb(t.muted))
            .px(px(7.))
            .py(px(2.))
            .child(self.0)
    }
}

/// A motion-free loading placeholder with a fixed height.
#[derive(IntoElement)]
#[must_use]
pub struct Skeleton {
    height: f32,
    width: Option<f32>,
    circle: bool,
}
impl Skeleton {
    /// Create a full-width placeholder with the given height in logical pixels.
    pub fn new(height: f32) -> Self {
        Self {
            height: height.max(0.),
            width: None,
            circle: false,
        }
    }
    /// Set a fixed width in logical pixels.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width.max(0.));
        self
    }
    /// Create a circular avatar placeholder.
    pub fn circle(diameter: f32) -> Self {
        Self {
            circle: true,
            ..Self::new(diameter).width(diameter)
        }
    }
}
impl RenderOnce for Skeleton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .h(px(self.height))
            .w_full()
            .when_some(self.width, |el, w| el.w(px(w)))
            .rounded(px(6.))
            .when(self.circle, |el| el.rounded_full())
            .bg(rgb(Theme::current(cx).border))
    }
}
