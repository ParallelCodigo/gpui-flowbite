//! Inline formatting on the same byte boundaries used by the native text editor.
use super::{Field, Textarea};
use crate::controls::Handler;
use gpui::{App, ElementId, SharedString, Window, prelude::*};
use std::{ops::Range, rc::Rc};

/// An inline style. Attributes can overlap.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u8)]
pub enum Format {
    /// Strong emphasis.
    Bold = 1,
    /// Italic emphasis.
    Italic = 2,
    /// A solid underline.
    Underline = 4,
}

/// A UTF-8 document with independent bold, italic and underline attributes.
/// Attribute storage is shared between renders and copied only when an edit changes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RichText {
    pub(super) text: SharedString,
    // One byte per source byte keeps indices compatible with GPUI and avoids splitting a scalar.
    pub(super) flags: Rc<Vec<u8>>,
}
impl RichText {
    /// Construct unformatted text.
    pub fn new(text: impl Into<SharedString>) -> Self {
        let text = text.into();
        Self {
            flags: Rc::new(vec![0; text.len()]),
            text,
        }
    }
    /// Borrow the plain text, without any decoration or markup.
    pub fn as_str(&self) -> &str {
        &self.text
    }
    /// Check for a style at a byte offset. Returns false past the end.
    pub fn has(&self, offset: usize, style: Format) -> bool {
        self.flags
            .get(offset)
            .is_some_and(|bits| bits & style as u8 != 0)
    }
    /// Toggle a nonempty UTF-8 byte range. Invalid boundaries leave the document unchanged.
    /// If only part is already formatted, apply the format to the entire range.
    pub fn toggle(&mut self, range: Range<usize>, style: Format) -> bool {
        if range.is_empty() || self.text.get(range.clone()).is_none() {
            return false;
        }
        let bits = style as u8;
        let values = &mut Rc::make_mut(&mut self.flags)[range];
        let remove = values.iter().all(|v| v & bits != 0);
        for v in values {
            if remove {
                *v &= !bits;
            } else {
                *v |= bits;
            }
        }
        true
    }
    pub(super) fn replace(&mut self, range: Range<usize>, inserted: usize, next: SharedString) {
        let at = if range.is_empty() {
            range.start.saturating_sub(1)
        } else {
            range.start
        };
        let inherited = self.flags.get(at).copied().unwrap_or_default();
        Rc::make_mut(&mut self.flags).splice(range, std::iter::repeat_n(inherited, inserted));
        self.text = next;
        debug_assert_eq!(self.text.len(), self.flags.len());
    }
}

#[derive(Clone)]
pub(super) struct Binding {
    pub(super) value: RichText,
    pub(super) change: Option<Handler<RichText>>,
}

/// Native multiline editor with a selection formatting toolbar and Ctrl/Cmd+B, I and U.
/// Store the full [`RichText`] document in the parent to keep formatting on redraw.
#[derive(IntoElement)]
pub struct RichTextEditor(Field);
impl RichTextEditor {
    /// Wrap a controlled rich document with a visible and accessible label.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, value: RichText) -> Self {
        let mut field = Textarea::new(id, label, value.text.clone()).0;
        field.rich = Some(Binding {
            value,
            change: None,
        });
        Self(field)
    }
    /// Choose between one and 64 visible text lines.
    pub fn rows(mut self, rows: u8) -> Self {
        self.0.rows = rows.clamp(1, 64);
        self
    }
    /// Disable both text edits and formatting.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.0.disabled = disabled;
        self
    }
    /// Receive the full next document on a text edit or formatting change.
    pub fn on_change(mut self, f: impl Fn(&RichText, &mut Window, &mut App) + 'static) -> Self {
        if let Some(rich) = &mut self.0.rich {
            rich.change = Some(Rc::new(f));
        }
        self
    }
}
impl RenderOnce for RichTextEditor {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        self.0.render(w, cx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formatting_survives_unicode_replacements() {
        let mut text = RichText::new("A💡Z");
        assert!(!text.toggle(1..2, Format::Bold));
        assert!(text.toggle(1..5, Format::Bold));
        assert!(text.toggle(0..5, Format::Italic));
        text.replace(1..5, 2, "AéZ".into());
        assert!(text.has(1, Format::Bold) && text.has(1, Format::Italic));
        assert!(!text.has(3, Format::Bold));
        assert!(text.toggle(1..3, Format::Bold));
        assert!(!text.has(1, Format::Bold));
    }
}
