//! Selection offsets in the editor are UTF-8 byte indices. Only the platform
//! input protocol uses UTF-16 code units. The painted lines also serve hit testing.
use super::{Field, Kind, Numeric};
use crate::{Theme, controls::Handler};
use gpui::{
    Bounds, ClipboardItem, ContentMask, Context, EntityInputHandler, FocusHandle, KeyDownEvent,
    MouseDownEvent, Pixels, Point, SharedString, TextAlign, TextInputAction,
    TextInputConfiguration, TextRun, UTF16Selection, UnderlineStyle, Window, WrappedLine, fill, px,
    rgb, size,
};
use std::ops::Range;
use unicode_segmentation::UnicodeSegmentation;

fn bytes(text: &str, offset: usize) -> usize {
    let mut units = 0;
    for (i, c) in text.char_indices() {
        units += c.len_utf16();
        if units > offset {
            return i;
        }
    }
    text.len()
}
fn byte_range(text: &str, range: Range<usize>) -> Range<usize> {
    bytes(text, range.start)..bytes(text, range.end.max(range.start))
}
fn utf16(text: &str, range: Range<usize>) -> Range<usize> {
    let start = text[..range.start].encode_utf16().count();
    start..start + text[range].encode_utf16().count()
}
fn line_height() -> Pixels {
    px(22.)
}

struct Line {
    start: usize,
    origin: Point<Pixels>,
    text: WrappedLine,
}

pub(super) struct Editor {
    focus: FocusHandle,
    kind: Kind,
    text: SharedString,
    hint: SharedString,
    label: SharedString,
    disabled: bool,
    number: Numeric,
    change: Option<Handler<SharedString>>,
    submit: Option<Handler<SharedString>>,
    anchor: usize,
    cursor: usize,
    marked: Option<Range<usize>>,
    pub(super) dragging: bool,
    lines: Vec<Line>,
    offset: Point<Pixels>,
    max_scroll: Pixels,
    reveal: bool,
}

impl Editor {
    pub(super) fn new(field: &Field, w: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle().tab_stop(true);
        cx.on_focus(&focus, w, |ed: &mut Self, _, cx| {
            ed.reveal = true;
            cx.notify();
        })
        .detach();
        cx.on_blur(&focus, w, |ed: &mut Self, w, cx| {
            ed.marked = None;
            ed.dragging = false;
            ed.commit_number(w, cx);
            cx.notify();
        })
        .detach();
        Self {
            focus,
            kind: field.kind,
            text: field.value.clone(),
            hint: SharedString::default(),
            label: field.label.clone(),
            disabled: field.disabled,
            number: field.number,
            change: None,
            submit: None,
            anchor: field.value.len(),
            cursor: field.value.len(),
            marked: None,
            dragging: false,
            lines: vec![],
            offset: Point::default(),
            max_scroll: px(0.),
            reveal: true,
        }
    }

    pub(super) fn sync(&mut self, field: &Field) -> FocusHandle {
        self.hint = field.placeholder.clone();
        self.label = field.label.clone();
        self.kind = field.kind;
        self.disabled = field.disabled;
        self.number = field.number;
        self.change = field.change.clone();
        self.submit = field.submit.clone();
        // A parent echo of an accepted edit must preserve the current IME marked range.
        if self.text != field.value {
            self.text = field.value.clone();
            self.cursor = self
                .text
                .floor_char_boundary(self.cursor.min(self.text.len()));
            self.anchor = self.cursor;
            self.marked = None;
            self.reveal = true;
        }
        if self.disabled {
            self.dragging = false;
            self.marked = None;
        }
        self.focus.clone()
    }

    fn selection(&self) -> Range<usize> {
        self.anchor.min(self.cursor)..self.cursor.max(self.anchor)
    }

    fn selection_changed(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.reveal = true;
        w.notify_text_selection_changed(&self.focus);
        cx.notify();
    }

    fn select(&mut self, index: usize, extend: bool, w: &mut Window, cx: &mut Context<Self>) {
        self.cursor = self.text.floor_char_boundary(index.min(self.text.len()));
        if !extend {
            self.anchor = self.cursor;
        }
        self.marked = None;
        self.selection_changed(w, cx);
    }

    fn accepts(&self, value: &str) -> bool {
        match self.kind {
            Kind::Number => {
                let unsigned = value.strip_prefix(['-', '+']).unwrap_or(value);
                unsigned.bytes().all(|c| c.is_ascii_digit() || c == b'.')
                    && unsigned.matches('.').count() <= 1
            }
            Kind::Phone => value
                .chars()
                .all(|c| c.is_ascii_digit() || "+() .-".contains(c)),
            _ => true,
        }
    }

    // All edit paths including IME replacements, paste and the step buttons land here.
    fn replace(
        &mut self,
        range: Range<usize>,
        inserted: &str,
        composing: bool,
        selected: Option<Range<usize>>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.disabled || self.change.is_none() {
            return;
        }
        let mut inserted = inserted.replace("\r\n", "\n").replace('\r', "\n");
        if self.kind != Kind::Multi {
            inserted = inserted.replace(['\n', '\t'], " ");
        }
        let mut next = self.text.to_string();
        let start = range.start;
        next.replace_range(range, &inserted);
        if !self.accepts(&next) {
            return;
        }
        let end = start + inserted.len();
        self.marked = (composing && start < end).then_some(start..end);
        self.anchor = end;
        self.cursor = end;
        if let Some(r) = selected {
            let selection = byte_range(&inserted, r);
            self.anchor = start + selection.start;
            self.cursor = start + selection.end;
        }
        let modified = next != self.text.as_ref();
        if modified {
            self.text = next.into();
            w.notify_text_input_changed(&self.focus);
        }
        self.selection_changed(w, cx);
        if modified && let Some(change) = &self.change {
            change(&self.text, w, cx);
        }
    }

    fn commit_number(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        if self.kind != Kind::Number || self.text.is_empty() {
            return;
        }
        let value = self
            .text
            .parse::<f64>()
            .ok()
            .map(|n| n.clamp(self.number.min, self.number.max).to_string())
            .unwrap_or_default();
        if value != self.text.as_ref() {
            self.replace(0..self.text.len(), &value, false, None, w, cx);
        }
    }

    pub(super) fn step(&mut self, direction: f64, w: &mut Window, cx: &mut Context<Self>) {
        let n = self.text.parse::<f64>().unwrap_or(0.);
        let delta = direction * self.number.step;
        let raw = (n + delta).clamp(self.number.min, self.number.max);
        // Remove floating point residue when stepping e.g. 0.2 by 0.1.
        let precision = |n: f64| n.to_string().split_once('.').map_or(0, |(_, s)| s.len());
        let digits = precision(n)
            .max(precision(delta))
            .max(precision(self.number.min))
            .max(precision(self.number.max));
        let value = format!("{raw:.digits$}");
        self.replace(0..self.text.len(), &value, false, None, w, cx);
    }

    pub(super) fn clear(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.replace(0..self.text.len(), "", false, None, w, cx);
        w.focus(&self.focus, cx);
    }

    pub(super) fn submit(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.commit_number(w, cx);
        if let Some(submit) = &self.submit {
            submit(&self.text, w, cx);
        }
    }

    fn previous(&self) -> usize {
        self.text[..self.cursor]
            .grapheme_indices(true)
            .next_back()
            .map_or(0, |(i, _)| i)
    }
    fn next(&self) -> usize {
        self.cursor
            + self.text[self.cursor..]
                .graphemes(true)
                .next()
                .map_or(0, str::len)
    }
    pub(super) fn key(&mut self, event: &KeyDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        if self.disabled || self.marked.is_some() {
            return;
        }
        let mods = event.keystroke.modifiers;
        let shortcut = mods.secondary(cx) && !mods.alt;
        let range = self.selection();
        let key = event.keystroke.key.as_str();
        match key {
            "a" if shortcut => {
                self.anchor = 0;
                self.select(self.text.len(), true, w, cx);
            }
            "c" | "x" if shortcut => {
                if !range.is_empty() {
                    cx.write_to_clipboard(ClipboardItem::new_string(
                        self.text[range.clone()].to_owned(),
                    ));
                    if key == "x" {
                        self.replace(range, "", false, None, w, cx);
                    }
                }
            }
            "v" if shortcut => {
                if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                    self.replace(range, &text, false, None, w, cx);
                }
            }
            "backspace" | "delete" => {
                let r = if !range.is_empty() {
                    range
                } else if key == "backspace" {
                    self.previous()..self.cursor
                } else {
                    self.cursor..self.next()
                };
                self.replace(r, "", false, None, w, cx);
            }
            "left" | "right" => {
                let to = if key == "left" {
                    if !mods.shift && !range.is_empty() {
                        range.start
                    } else {
                        self.previous()
                    }
                } else if !mods.shift && !range.is_empty() {
                    range.end
                } else {
                    self.next()
                };
                self.select(to, mods.shift, w, cx);
            }
            "home" | "end" => {
                let to = if key == "home" {
                    if shortcut {
                        0
                    } else {
                        self.text[..self.cursor].rfind('\n').map_or(0, |i| i + 1)
                    }
                } else if shortcut {
                    self.text.len()
                } else {
                    self.text[self.cursor..]
                        .find('\n')
                        .map_or(self.text.len(), |i| self.cursor + i)
                };
                self.select(to, mods.shift, w, cx);
            }
            "up" | "down" if self.kind == Kind::Number => {
                self.step(if key == "up" { 1. } else { -1. }, w, cx)
            }
            "up" | "down" if self.kind == Kind::Multi => {
                if let Some(mut p) = self.position(self.cursor) {
                    p.y += line_height() * if key == "up" { -0.5 } else { 1.5 };
                    self.select(self.hit(p), mods.shift, w, cx);
                }
            }
            "enter" if self.kind == Kind::Multi && !shortcut => {
                self.replace(range, "\n", false, None, w, cx)
            }
            "enter" => self.submit(w, cx),
            _ => return,
        }
        w.prevent_default();
        cx.stop_propagation();
    }

    pub(super) fn press(&mut self, event: &MouseDownEvent, w: &mut Window, cx: &mut Context<Self>) {
        let index = self.hit(event.position);
        self.dragging = true;
        if event.click_count >= 3 {
            self.anchor = 0;
            self.select(self.text.len(), true, w, cx);
        } else if event.click_count == 2 {
            let (start, end) = self
                .text
                .split_word_bound_indices()
                .find(|(i, s)| index < *i + s.len())
                .map_or((index, index), |(i, s)| (i, i + s.len()));
            self.anchor = start;
            self.select(end, true, w, cx);
        } else {
            self.select(index, event.modifiers.shift, w, cx);
        }
    }

    pub(super) fn drag(&mut self, p: Point<Pixels>, w: &mut Window, cx: &mut Context<Self>) {
        if self.dragging {
            self.select(self.hit(p), true, w, cx);
        }
    }

    pub(super) fn scroll(&mut self, delta: Pixels, cx: &mut Context<Self>) {
        let next = (self.offset.y - delta).clamp(px(0.), self.max_scroll);
        if next != self.offset.y {
            self.offset.y = next;
            self.reveal = false;
            cx.stop_propagation();
            cx.notify();
        }
    }

    fn position(&self, index: usize) -> Option<Point<Pixels>> {
        let row = self.lines.iter().rev().find(|r| r.start <= index)?;
        let local = row
            .text
            .position_for_index((index - row.start).min(row.text.len()), line_height())?;
        Some(row.origin + local)
    }

    fn hit(&self, p: Point<Pixels>) -> usize {
        let Some(row) = self.lines.iter().rev().find(|r| p.y >= r.origin.y) else {
            return 0;
        };
        if p.y >= row.origin.y + row.text.size(line_height()).height {
            return self.text.len();
        }
        let column = row
            .text
            .closest_index_for_position(p - row.origin, line_height())
            .unwrap_or_else(|i| i);
        self.text
            .floor_char_boundary((row.start + column).min(self.text.len()))
    }

    pub(super) fn paint(&mut self, bounds: Bounds<Pixels>, w: &mut Window, cx: &mut Context<Self>) {
        let focused = !self.disabled && self.focus.is_focused(w);
        let theme = Theme::current(cx);
        let display = if !self.text.is_empty() {
            self.text.clone()
        } else if self.kind == Kind::Floating && !focused {
            self.label.clone()
        } else {
            self.hint.clone()
        };
        let color = if self.text.is_empty() {
            theme.muted
        } else {
            theme.text
        };
        let select = if focused { self.selection() } else { 0..0 };
        let marked = self.marked.clone().unwrap_or(0..0);
        // Decorations share the exact glyph layout used to compute IME and pointer positions.
        let mut edges = [
            0,
            select.start,
            select.end,
            marked.start,
            marked.end,
            display.len(),
        ];
        edges.sort_unstable();
        let font = w.text_style().font();
        let runs = edges
            .windows(2)
            .filter(|p| p[0] != p[1])
            .map(|p| TextRun {
                len: p[1] - p[0],
                font: font.clone(),
                color: rgb(color).into(),
                background_color: select
                    .contains(&p[0])
                    .then(|| rgb(theme.primary.soft).into()),
                underline: marked.contains(&p[0]).then(|| UnderlineStyle {
                    thickness: px(1.),
                    color: Some(rgb(theme.primary.text).into()),
                    wavy: false,
                }),
                strikethrough: None,
            })
            .collect::<Vec<_>>();
        let height = line_height();
        let wrap = (self.kind == Kind::Multi).then_some(bounds.size.width.max(px(1.)));
        let shaped = w
            .text_system()
            .shape_text(display, px(14.), &runs, wrap, None)
            .unwrap_or_default();
        let mut origin = bounds.origin;
        let mut start = 0;
        let mut width = px(0.);
        self.lines.clear();
        for line in shaped {
            let size = line.size(height);
            width = width.max(size.width);
            // GPUI splits on newlines and keeps soft wraps inside each logical line.
            let next_start = start + line.len() + 1;
            self.lines.push(Line {
                start,
                origin,
                text: line,
            });
            start = next_start;
            origin.y += size.height;
        }
        let caret = self.position(self.cursor).unwrap_or(bounds.origin) - bounds.origin;
        self.max_scroll = (origin.y - bounds.bottom()).max(px(0.));
        if self.reveal {
            self.offset.x = self
                .offset
                .x
                .min(caret.x)
                .max(caret.x + px(2.) - bounds.size.width);
            self.offset.y = self
                .offset
                .y
                .min(caret.y)
                .max(caret.y + height - bounds.size.height);
            self.reveal = false;
        }
        self.offset.x = self
            .offset
            .x
            .clamp(px(0.), (width + px(2.) - bounds.size.width).max(px(0.)));
        self.offset.y = self.offset.y.clamp(px(0.), self.max_scroll);
        w.with_content_mask(Some(ContentMask { bounds }), |w| {
            for row in &mut self.lines {
                row.origin -= self.offset;
                if row.origin.y > bounds.bottom()
                    || row.origin.y + row.text.size(height).height < bounds.top()
                {
                    continue;
                }
                let _ = row
                    .text
                    .paint_background(row.origin, height, TextAlign::Left, None, w, cx);
                let _ = row
                    .text
                    .paint(row.origin, height, TextAlign::Left, None, w, cx);
            }
            if focused && select.is_empty() {
                w.paint_quad(fill(
                    Bounds::new(bounds.origin + caret - self.offset, size(px(1.5), height)),
                    rgb(theme.primary.text),
                ));
            }
        });
    }
}

impl EntityInputHandler for Editor {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let r = byte_range(&self.text, range);
        *adjusted = Some(utf16(&self.text, r.clone()));
        Some(self.text[r].to_string())
    }
    fn selected_text_range(
        &mut self,
        ignore: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        if self.disabled && !ignore {
            return None;
        }
        Some(UTF16Selection {
            range: utf16(&self.text, self.selection()),
            reversed: self.cursor < self.anchor,
        })
    }
    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.clone().map(|r| utf16(&self.text, r))
    }
    fn unmark_text(&mut self, w: &mut Window, cx: &mut Context<Self>) {
        self.marked = None;
        self.selection_changed(w, cx);
    }
    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let r = range
            .map(|r| byte_range(&self.text, r))
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.selection());
        self.replace(r, text, false, None, w, cx);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let r = range
            .map(|r| byte_range(&self.text, r))
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.selection());
        self.replace(r, text, true, selected, w, cx);
    }
    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let r = byte_range(&self.text, range);
        let start = self.position(r.start).unwrap_or(bounds.origin);
        let end = self.position(r.end).unwrap_or(start);
        let width = if end.y == start.y {
            end.x - start.x
        } else {
            bounds.right() - start.x
        };
        Some(Bounds::new(start, size(width.max(px(1.)), line_height())))
    }
    fn character_index_for_point(
        &mut self,
        p: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        Some(self.text[..self.hit(p)].encode_utf16().count())
    }
    fn set_selected_text_range(&mut self, r: Range<usize>, w: &mut Window, cx: &mut Context<Self>) {
        let r = byte_range(&self.text, r);
        self.anchor = r.start;
        self.cursor = r.end;
        self.selection_changed(w, cx);
    }
    fn text_length_utf16(&mut self, _: &mut Window, _: &mut Context<Self>) -> Option<usize> {
        Some(self.text.encode_utf16().count())
    }
    fn accepts_text_input(&self, _: &mut Window, _: &mut Context<Self>) -> bool {
        !self.disabled && self.change.is_some()
    }
    fn text_input_configuration(
        &mut self,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> TextInputConfiguration {
        TextInputConfiguration {
            input_action: match self.kind {
                Kind::Multi => TextInputAction::Enter,
                Kind::Search => TextInputAction::Search,
                _ => TextInputAction::Done,
            },
            ..Default::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{InputField, NumberInput, PhoneInput};
    use gpui::{AppContext, TestAppContext};

    #[gpui::test]
    fn ime_replaces_composition_using_utf16(cx: &mut TestAppContext) {
        cx.add_empty_window().update(|w, cx| {
            let field = InputField::new("input", "Input", "A😀Z")
                .on_change(|_, _, _| {})
                .0;
            let ed = cx.new(|cx| Editor::new(&field, w, cx));
            ed.update(cx, |e, cx| {
                e.sync(&field);
                e.replace_and_mark_text_in_range(Some(1..3), "に", Some(1..1), w, cx);
                assert_eq!(e.text.as_ref(), "AにZ");
                assert_eq!(e.marked_text_range(w, cx), Some(1..2));
                e.replace_text_in_range(None, "日本", w, cx);
                assert_eq!(e.text.as_ref(), "A日本Z");
                assert_eq!(e.selected_text_range(false, w, cx).unwrap().range, 3..3);
                assert!(e.marked.is_none());
            });
        });
    }

    #[gpui::test]
    fn decimal_stepping_and_commit(cx: &mut TestAppContext) {
        cx.add_empty_window().update(|w, cx| {
            let field = NumberInput::new("input", "Price", "0.2")
                .step(0.1)
                .limits(0., 1.)
                .on_change(|_, _, _| {})
                .0;
            let ed = cx.new(|cx| Editor::new(&field, w, cx));
            ed.update(cx, |e, cx| {
                e.sync(&field);
                e.step(1., w, cx);
                assert_eq!(e.text.as_ref(), "0.3");
                e.replace_text_in_range(Some(0..3), "99", w, cx);
                e.commit_number(w, cx);
                assert_eq!(e.text.as_ref(), "1");
                e.replace_text_in_range(None, "..", w, cx);
                assert_eq!(e.text.as_ref(), "1");
            });
        });
    }

    #[gpui::test]
    fn phone_rejects_letters_and_accepts_formatting(cx: &mut TestAppContext) {
        cx.add_empty_window().update(|w, cx| {
            let field = PhoneInput::new("input", "Phone", "")
                .on_change(|_, _, _| {})
                .0;
            let ed = cx.new(|cx| Editor::new(&field, w, cx));
            ed.update(cx, |e, cx| {
                e.sync(&field);
                e.replace_text_in_range(None, "+1 (555) 010-1000", w, cx);
                e.replace_text_in_range(None, "abc", w, cx);
                assert_eq!(e.text.as_ref(), "+1 (555) 010-1000");
            });
        });
    }
}
