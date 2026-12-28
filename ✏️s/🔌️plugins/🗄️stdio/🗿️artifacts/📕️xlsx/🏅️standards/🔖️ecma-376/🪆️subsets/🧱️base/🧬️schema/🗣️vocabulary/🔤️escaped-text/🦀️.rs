//! 🔤️ SpreadsheetML ST_Xstring element text.

use std::{borrow::Cow, fmt::Write};

/// 🌊️ Incremental ST_Xstring decoding with bounded storage and no allocation.
/// Drain `pop(false)` before each `push`. At the element boundary drain `pop(true)`
/// until it returns `None`, then reset with `Default` before accepting more input.
#[derive(Clone, Copy, Debug)]
pub struct CellTextDecoder {
    pending: [char; 14],
    len: usize,
    literal: usize,
    ended: bool,
}

impl Default for CellTextDecoder {
    fn default() -> Self { Self { pending: ['\0'; 14], len: 0, literal: 0, ended: false } }
}

enum Escape { Pending, Invalid, Unit(u16) }

impl CellTextDecoder {
    /// 📥️ Supplies one character after all currently available output is drained.
    pub fn push(&mut self, ch: char) {
        assert!(!self.ended && self.len < self.pending.len(), "drain the decoder before pushing");
        self.pending[self.len] = ch;
        self.len += 1;
    }

    fn consume(&mut self, count: usize) {
        self.pending.copy_within(count..self.len, 0);
        self.len -= count;
    }

    fn escape(&self, start: usize) -> Escape {
        let mut unit = 0u16;
        for offset in 0..7 {
            let Some(&ch) = self.pending.get(start + offset).filter(|_| start + offset < self.len) else { return Escape::Pending };
            match offset {
                0 if ch == '_' => (),
                1 if ch == 'x' => (),
                2..=5 => match ch.to_digit(16).filter(|_| ch.is_ascii_hexdigit()) {
                    Some(digit) => unit = (unit << 4) | digit as u16,
                    None => return Escape::Invalid,
                },
                6 if ch == '_' => (),
                _ => return Escape::Invalid,
            }
        }
        Escape::Unit(unit)
    }

    /// 📤️ Emits the next decoded character, or waits for input unless `end` closes the element.
    pub fn pop(&mut self, end: bool) -> Option<char> {
        assert!(!self.ended || end, "finish draining before resetting the decoder");
        self.ended |= end;
        if self.len == 0 { return None; }
        if self.literal != 0 {
            self.literal -= 1;
            let ch = self.pending[0];
            self.consume(1);
            return Some(ch);
        }
        if self.pending[0] != '_' {
            let ch = self.pending[0];
            self.consume(1);
            return Some(ch);
        }
        match self.escape(0) {
            Escape::Pending if !end => None,
            Escape::Pending | Escape::Invalid => {
                let count = if self.len >= 2 && self.pending[1] == 'x' { 2 } else { 1 };
                self.literal = count - 1;
                self.consume(1);
                Some('_')
            }
            Escape::Unit(first) => {
                if let Some(ch) = char::from_u32(u32::from(first)) {
                    self.consume(7);
                    return Some(ch);
                }
                if (0xD800..=0xDBFF).contains(&first) {
                    match self.escape(7) {
                        Escape::Pending if !end => return None,
                        Escape::Unit(second) if (0xDC00..=0xDFFF).contains(&second) => {
                            let code = 0x10000 + ((u32::from(first) - 0xD800) << 10) + u32::from(second) - 0xDC00;
                            self.consume(14);
                            return char::from_u32(code);
                        }
                        _ => (),
                    }
                }
                self.literal = 6;
                self.consume(1);
                Some('_')
            }
        }
    }
}

fn escape_digits(text: &str) -> Option<&str> {
    let tail = text.strip_prefix("_x")?;
    let digits = tail.as_bytes().get(..4)?;
    digits.iter().all(u8::is_ascii_hexdigit).then(|| &tail[..4])
}

fn escaped_unit(text: &str) -> Option<u16> {
    (text.as_bytes().get(6) == Some(&b'_')).then_some(())?;
    u16::from_str_radix(escape_digits(text)?, 16).ok()
}

fn escaped_char(first: u16, tail: &str) -> Option<(char, usize)> {
    if let Some(ch) = char::from_u32(u32::from(first)) {
        return Some((ch, 7));
    }
    if !(0xD800..=0xDBFF).contains(&first) {
        return None;
    }
    let second = escaped_unit(tail).filter(|unit| (0xDC00..=0xDFFF).contains(unit))?;
    let code = 0x10000 + ((u32::from(first) - 0xD800) << 10) + u32::from(second) - 0xDC00;
    char::from_u32(code).map(|ch| (ch, 14))
}

/// 📖️ Decodes each Xstring escape exactly once, preserving malformed escape spellings.
pub fn decode_cell_text(text: &str) -> Cow<'_, str> {
    let mut output = None;
    let mut copied = 0;
    let mut next = 0;
    while let Some(found) = text[next..].find("_x") {
        let start = next + found;
        let Some(unit) = escaped_unit(&text[start..]) else {
            next = start + 2;
            continue;
        };
        if let Some((ch, len)) = escaped_char(unit, &text[start + 7..]) {
            let output = output.get_or_insert_with(|| String::with_capacity(text.len()));
            output.push_str(&text[copied..start]);
            output.push(ch);
            copied = start + len;
            next = copied;
        } else {
            next = start + 7;
        }
    }
    match output {
        Some(mut output) => {
            output.push_str(&text[copied..]);
            Cow::Owned(output)
        }
        None => Cow::Borrowed(text),
    }
}

fn requires_codepoint_escape(ch: char) -> bool {
    matches!(ch, '\u{0}'..='\u{8}' | '\u{b}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}')
}

fn needs_escape(ch: char, remaining: &str) -> bool {
    requires_codepoint_escape(ch)
        || (ch == '_' && escape_digits(remaining).is_some() && remaining[6..].chars().next().is_some_and(|tail| tail == '_' || requires_codepoint_escape(tail)))
}

/// 🖋️ Encodes XML-invalid characters, carriage returns and literal escape-shaped text.
pub fn encode_cell_text(text: &str) -> Cow<'_, str> {
    let Some((start, _)) = text.char_indices().find(|&(at, ch)| needs_escape(ch, &text[at..])) else {
        return Cow::Borrowed(text);
    };
    let mut output = String::with_capacity(text.len());
    output.push_str(&text[..start]);
    let remaining = &text[start..];
    for (at, ch) in remaining.char_indices() {
        if needs_escape(ch, &remaining[at..]) {
            write!(output, "_x{:04X}_", u32::from(ch)).expect("writing to a String succeeds");
        } else {
            output.push(ch);
        }
    }
    Cow::Owned(output)
}
