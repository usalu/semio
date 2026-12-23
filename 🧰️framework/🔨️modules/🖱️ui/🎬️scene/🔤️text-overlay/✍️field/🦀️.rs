//! ✍️ The editing state a host without a native text field keeps for one overlay: selection, composition and undo.
use super::{text_overlay_line, text_overlay_line_bounds, text_overlay_vertical, text_overlay_caret, TextOverlayLine};

/// 🧭️ Where one caret command moves to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextOverlayMotion {
    Left,
    Right,
    WordLeft,
    WordRight,
    Up,
    Down,
    LineStart,
    LineEnd,
    TextStart,
    TextEnd,
}

#[derive(Clone, Debug)]
struct Snapshot {
    value: String,
    anchor: usize,
    head: usize,
}

/// ✍️ One field: offsets are kept in bytes and exchanged in UTF-16 code units, as the published line stops are.
#[derive(Clone, Debug, Default)]
pub struct TextOverlayField {
    value: String,
    anchor: usize,
    head: usize,
    composition: Option<(usize, usize)>,
    goal: Option<f64>,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    typing: bool,
    limit: Option<usize>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Space,
    Word,
    Other,
}

fn class(scalar: char) -> Class {
    if scalar.is_whitespace() {
        Class::Space
    } else if scalar.is_alphanumeric() || scalar == '_' {
        Class::Word
    } else {
        Class::Other
    }
}

/// 🔪️ Line breaks normalised to `\n` and control characters other than tab dropped.
fn admitted(text: &str) -> String {
    text.replace("\r\n", "\n").chars().map(|scalar| if scalar == '\r' { '\n' } else { scalar }).filter(|scalar| matches!(scalar, '\n' | '\t') || !scalar.is_control()).collect()
}

impl TextOverlayField {
    pub fn new(value: &str) -> Self {
        Self { value: value.into(), anchor: value.len(), head: value.len(), ..Default::default() }
    }

    /// 📏️ The field with a longest value in UTF-8 bytes: text that would pass it is refused as a whole.
    pub fn limited(mut self, limit: Option<usize>) -> Self {
        self.limit = limit;
        self
    }

    fn fits(&self, replaced: usize, text: &str) -> bool {
        self.limit.is_none_or(|limit| self.value.len() - replaced + text.len() <= limit)
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    /// 🔢️ The selection as `(anchor, head)` in UTF-16 code units.
    pub fn selection(&self) -> (u32, u32) {
        (self.units(self.anchor), self.units(self.head))
    }

    /// 🎼️ The range an input method is composing, in UTF-16 code units.
    pub fn composition(&self) -> Option<(u32, u32)> {
        self.composition.map(|(start, end)| (self.units(start), self.units(end)))
    }

    pub fn selected(&self) -> &str {
        &self.value[self.anchor.min(self.head)..self.anchor.max(self.head)]
    }

    fn units(&self, byte: usize) -> u32 {
        self.value[..byte].encode_utf16().count() as u32
    }

    fn byte(&self, units: u32) -> usize {
        let mut seen = 0;
        for (at, scalar) in self.value.char_indices() {
            if seen >= units {
                return at;
            }
            seen += scalar.len_utf16() as u32;
        }
        self.value.len()
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot { value: self.value.clone(), anchor: self.anchor, head: self.head }
    }

    fn remember(&mut self) {
        self.undo.push(self.snapshot());
        if self.undo.len() > 256 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    fn settle(&mut self) {
        self.goal = None;
        self.typing = false;
    }

    fn splice(&mut self, start: usize, end: usize, text: &str) {
        self.value.replace_range(start..end, text);
        self.head = start + text.len();
        self.anchor = self.head;
    }

    /// ⌨️ Replaces the selection; a run of typed letters is one undo step. `false` when the text did not fit and nothing changed.
    pub fn insert(&mut self, text: &str) -> bool {
        let text = admitted(text);
        if text.is_empty() && self.anchor == self.head {
            return true;
        }
        if !self.fits(self.anchor.abs_diff(self.head), &text) {
            return false;
        }
        let run = text.chars().count() == 1 && text.chars().all(|scalar| class(scalar) != Class::Space) && self.anchor == self.head;
        if !(run && self.typing) {
            self.remember();
        }
        self.splice(self.anchor.min(self.head), self.anchor.max(self.head), &text);
        self.goal = None;
        self.typing = run;
        true
    }

    pub fn delete(&mut self, forward: bool, word: bool, lines: &[TextOverlayLine]) {
        let (mut start, mut end) = (self.anchor.min(self.head), self.anchor.max(self.head));
        if start == end {
            let other = self.target(match (forward, word) {
                (false, false) => TextOverlayMotion::Left,
                (false, true) => TextOverlayMotion::WordLeft,
                (true, false) => TextOverlayMotion::Right,
                (true, true) => TextOverlayMotion::WordRight,
            }, lines);
            (start, end) = (start.min(other), end.max(other));
        }
        if start == end {
            return;
        }
        self.remember();
        self.splice(start, end, "");
        self.settle();
    }

    /// 👣️ One cluster back or forward: the neighbouring engine stop when the published lines still describe the value, else one scalar.
    fn step(&self, forward: bool, lines: &[TextOverlayLine]) -> usize {
        let scalar = if forward { self.value[self.head..].chars().next().map_or(self.head, |next| self.head + next.len_utf8()) } else { self.value[..self.head].chars().next_back().map_or(0, |last| self.head - last.len_utf8()) };
        let length = self.units(self.value.len());
        if lines.last().and_then(|line| line.stops.last()).is_none_or(|stop| stop.offset != length) {
            return scalar;
        }
        let at = self.units(self.head);
        let offsets = lines.iter().flat_map(|line| line.stops.iter().map(|stop| stop.offset));
        let found = if forward { offsets.filter(|offset| *offset > at).min() } else { offsets.filter(|offset| *offset < at).max() };
        found.map_or(scalar, |offset| self.byte(offset))
    }

    fn word(&self, forward: bool) -> usize {
        if forward {
            let rest = &self.value[self.head..];
            let trimmed = rest.trim_start_matches(|scalar| class(scalar) == Class::Space);
            let kind = trimmed.chars().next().map(class);
            let after = trimmed.trim_start_matches(|scalar| Some(class(scalar)) == kind);
            self.value.len() - after.len()
        } else {
            let rest = self.value[..self.head].trim_end_matches(|scalar| class(scalar) == Class::Space);
            let kind = rest.chars().next_back().map(class);
            rest.trim_end_matches(|scalar| Some(class(scalar)) == kind).len()
        }
    }

    fn target(&self, motion: TextOverlayMotion, lines: &[TextOverlayLine]) -> usize {
        use TextOverlayMotion::*;
        match motion {
            Left => self.step(false, lines),
            Right => self.step(true, lines),
            WordLeft => self.word(false),
            WordRight => self.word(true),
            TextStart => 0,
            TextEnd => self.value.len(),
            LineStart | LineEnd => {
                let (start, end) = text_overlay_line_bounds(lines, text_overlay_line(lines, self.units(self.head)));
                if lines.is_empty() { self.head } else { self.byte(if motion == LineStart { start } else { end }) }
            }
            Up | Down => {
                let at = self.units(self.head);
                let goal = self.goal.or_else(|| text_overlay_caret(lines, at).map(|caret| caret.x)).unwrap_or(0.0);
                self.byte(text_overlay_vertical(lines, at, if motion == Up { -1 } else { 1 }, goal))
            }
        }
    }

    /// 🧭️ Moves the caret; `extend` keeps the anchor, a plain horizontal step out of a selection lands on its edge.
    pub fn motion(&mut self, motion: TextOverlayMotion, extend: bool, lines: &[TextOverlayLine]) {
        use TextOverlayMotion::*;
        let goal = matches!(motion, Up | Down).then(|| self.goal.or_else(|| text_overlay_caret(lines, self.units(self.head)).map(|caret| caret.x))).flatten();
        let head = match motion {
            Left if !extend && self.anchor != self.head => self.anchor.min(self.head),
            Right if !extend && self.anchor != self.head => self.anchor.max(self.head),
            _ => self.target(motion, lines),
        };
        self.head = head;
        if !extend {
            self.anchor = head;
        }
        self.settle();
        self.goal = goal;
    }

    /// 🖱️ Puts the caret at a UTF-16 offset, extending the selection when `extend`.
    pub fn place(&mut self, offset: u32, extend: bool) {
        self.head = self.byte(offset);
        if !extend {
            self.anchor = self.head;
        }
        self.settle();
    }

    pub fn select_all(&mut self) {
        (self.anchor, self.head) = (0, self.value.len());
        self.settle();
    }

    /// 🔠️ Selects the run of letters, spaces or marks around an offset.
    pub fn select_word(&mut self, offset: u32) {
        let at = self.byte(offset);
        let Some(kind) = self.value[at..].chars().next().filter(|scalar| *scalar != '\n').or_else(|| self.value[..at].chars().next_back()).map(class) else { return };
        let same = |scalar: char| class(scalar) == kind && scalar != '\n';
        self.anchor = self.value[..at].trim_end_matches(same).len();
        self.head = self.value.len() - self.value[at..].trim_start_matches(same).len();
        self.settle();
    }

    /// 📏️ Selects the paragraph around an offset, between its line breaks.
    pub fn select_paragraph(&mut self, offset: u32) {
        let at = self.byte(offset);
        self.anchor = self.value[..at].rfind('\n').map_or(0, |index| index + 1);
        self.head = self.value[at..].find('\n').map_or(self.value.len(), |index| at + index);
        self.settle();
    }

    /// ✂️ Removes and returns the selection, `None` when nothing is selected.
    pub fn cut(&mut self) -> Option<String> {
        let text = self.selected().to_owned();
        if text.is_empty() {
            return None;
        }
        self.insert("");
        Some(text)
    }

    /// 🎼️ Shows what an input method is composing in place of the selection or of its previous preedit.
    pub fn compose(&mut self, preedit: &str) {
        let (start, end) = match self.composition {
            Some(range) => range,
            None => {
                self.remember();
                (self.anchor.min(self.head), self.anchor.max(self.head))
            }
        };
        self.splice(start, end, preedit);
        self.composition = (!preedit.is_empty()).then(|| (start, start + preedit.len()));
        self.settle();
    }

    /// ✅️ Ends a composition with its committed text; without one, the text is typed. `false` when it did not fit: the value
    /// and selection are then those from before the composition.
    pub fn composed(&mut self, text: &str) -> bool {
        let Some((start, end)) = self.composition.take() else { return self.insert(text) };
        let text = admitted(text);
        if !self.fits(end - start, &text) {
            if let Some(before) = self.undo.pop() {
                self.restore(before);
            }
            return false;
        }
        self.splice(start, end, &text);
        self.settle();
        true
    }

    pub fn undo(&mut self) {
        let Some(previous) = self.undo.pop() else { return };
        self.redo.push(self.snapshot());
        self.restore(previous);
    }

    pub fn redo(&mut self) {
        let Some(next) = self.redo.pop() else { return };
        self.undo.push(self.snapshot());
        self.restore(next);
    }

    fn restore(&mut self, snapshot: Snapshot) {
        (self.value, self.anchor, self.head) = (snapshot.value, snapshot.anchor, snapshot.head);
        self.composition = None;
        self.settle();
    }
}
