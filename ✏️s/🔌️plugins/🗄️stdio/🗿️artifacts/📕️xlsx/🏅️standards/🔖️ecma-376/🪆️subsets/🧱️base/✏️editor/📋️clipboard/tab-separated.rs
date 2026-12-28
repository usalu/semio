//! 📋️ Bounded, resumable worksheet clipboard text grammar.

use super::MAX_CELLS;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Field {
    Start,
    Bare,
    Quoted,
    Closed,
}

/// 🧩 One bounded grammar result for a clipboard field or row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TabSeparatedAction {
    Text(char),
    FieldEnd,
    RowEnd,
    Ready,
}

/// 🧭 A parser position tied to the caller's original clipboard text.
pub(super) struct TabSeparatedActions {
    source: usize,
    length: usize,
    position: usize,
    remaining: usize,
    field: Field,
    row_open: bool,
    row_end: bool,
}

impl TabSeparatedActions {
    pub(super) fn new(text: &str) -> Self {
        Self {
            source: text.as_ptr() as usize,
            length: text.len(),
            position: 0,
            remaining: MAX_CELLS,
            field: Field::Start,
            row_open: false,
            row_end: false,
        }
    }

    pub(super) fn position(&self) -> usize { self.position }

    pub(super) fn matches_source(&self, text: &str) -> bool {
        self.source == text.as_ptr() as usize && self.length == text.len()
    }

    fn finish_field(&mut self, row_end: bool) -> Result<TabSeparatedAction, &'static str> {
        self.remaining = self.remaining.checked_sub(1).ok_or("the clipboard holds more than the paste capacity")?;
        self.field = Field::Start;
        self.row_open = !row_end;
        self.row_end = row_end;
        Ok(TabSeparatedAction::FieldEnd)
    }

    /// ⏱️ Consumes up to the supplied grammar units without allocating field or row storage.
    pub(super) fn next(&mut self, text: &str, units: usize) -> Result<Option<TabSeparatedAction>, &'static str> {
        if !self.matches_source(text) { return Err("clipboard text source changed"); }
        use TabSeparatedAction::{Ready, RowEnd, Text};

        for _ in 0..units {
            if self.row_end {
                self.row_end = false;
                return Ok(Some(RowEnd));
            }
            let Some(character) = text[self.position..].chars().next() else {
                if self.field == Field::Quoted { return Err("unterminated quoted field"); }
                return if self.row_open { self.finish_field(true).map(Some) } else { Ok(Some(Ready)) };
            };
            self.position += character.len_utf8();
            let next_byte = text.as_bytes().get(self.position);
            if self.field == Field::Quoted {
                match character {
                    '"' if next_byte == Some(&b'"') => {
                        self.position += 1;
                        return Ok(Some(Text('"')));
                    }
                    '"' => self.field = Field::Closed,
                    _ => return Ok(Some(Text(character))),
                }
                continue;
            }

            match character {
                '\t' => return self.finish_field(false).map(Some),
                '\r' | '\n' => {
                    if character == '\r' && next_byte == Some(&b'\n') { self.position += 1; }
                    return self.finish_field(true).map(Some);
                }
                '"' if self.field == Field::Start => {
                    self.field = Field::Quoted;
                    self.row_open = true;
                }
                _ if self.field == Field::Closed => return Err("unexpected text after quoted clipboard field"),
                _ => {
                    self.field = Field::Bare;
                    self.row_open = true;
                    return Ok(Some(Text(character)));
                }
            }
        }
        Ok(None)
    }
}

/// 📥 Collects the shared grammar's actions for the ordinary synchronous clipboard reducer.
pub(super) fn collect(text: &str) -> Result<Vec<Vec<String>>, &'static str> {
    use TabSeparatedAction::{FieldEnd, Ready, RowEnd, Text};
    let mut actions = TabSeparatedActions::new(text);
    let (mut rows, mut row, mut field) = (Vec::new(), Vec::new(), String::new());
    loop {
        match actions.next(text, usize::MAX)? {
            Some(Text(character)) => field.push(character),
            Some(FieldEnd) => row.push(std::mem::take(&mut field)),
            Some(RowEnd) => rows.push(std::mem::take(&mut row)),
            Some(Ready) => return Ok(rows),
            None => unreachable!("a clipboard text is shorter than the grammar grant"),
        }
    }
}
