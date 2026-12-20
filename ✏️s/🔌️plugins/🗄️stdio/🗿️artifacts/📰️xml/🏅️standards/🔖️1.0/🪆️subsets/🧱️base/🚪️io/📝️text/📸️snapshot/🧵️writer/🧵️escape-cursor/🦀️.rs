//! 🧵️ Resumable XML text and attribute escaping.

/// 🏷️ Selects XML character-data or attribute escaping.
#[derive(Clone, Copy)]
pub(crate) enum EscapeMode {
    Text,
    Attribute,
    Raw,
}

/// 🌊️ Emits bounded bytes from one immutable input supplied on every turn.
pub(crate) struct EscapeCursor {
    mode: EscapeMode,
    position: usize,
    pending_pos: usize,
}

impl EscapeCursor {
    pub(crate) fn new(mode: EscapeMode) -> Self {
        Self { mode, position: 0, pending_pos: 0 }
    }

    pub(crate) fn is_done(&self, input: &str) -> bool {
        self.position == input.len()
    }

    pub(crate) fn reset(&mut self) {
        self.position = 0;
        self.pending_pos = 0;
    }

    pub(crate) fn next_byte_work(&self, input: &str) -> u64 {
        if self.is_done(input) { return 0; }
        let (bytes, _) = self.encoded(input);
        if self.pending_pos + 1 == bytes.len() { 5 } else { 3 }
    }

    fn encoded<'a>(&self, input: &'a str) -> (&'a [u8], usize) {
        let ch = input[self.position..].chars().next().unwrap();
        let len = ch.len_utf8();
        let bytes = replacement(self.mode, ch).map_or_else(|| &input.as_bytes()[self.position..self.position + len], str::as_bytes);
        (bytes, len)
    }

    pub(crate) fn next_byte(&mut self, input: &str) -> Option<u8> {
        if self.is_done(input) { return None; }
        let (bytes, source_len) = self.encoded(input);
        let byte = bytes[self.pending_pos];
        self.pending_pos += 1;
        if self.pending_pos == bytes.len() {
            self.position += source_len;
            self.pending_pos = 0;
        }
        Some(byte)
    }

    pub(crate) fn write(&mut self, input: &str, output: &mut [u8]) -> usize {
        let mut written = 0;
        while written < output.len() && !self.is_done(input) {
            let (bytes, source_len) = self.encoded(input);
            let count = (output.len() - written).min(bytes.len() - self.pending_pos);
            output[written..written + count].copy_from_slice(&bytes[self.pending_pos..self.pending_pos + count]);
            written += count;
            self.pending_pos += count;
            if self.pending_pos == bytes.len() {
                self.position += source_len;
                self.pending_pos = 0;
            }
        }
        written
    }
}

fn replacement(mode: EscapeMode, ch: char) -> Option<&'static str> {
    match (mode, ch) {
        (EscapeMode::Raw, _) => None,
        (_, '&') => Some("&amp;"),
        (_, '<') => Some("&lt;"),
        (EscapeMode::Text, '>') => Some("&gt;"),
        (EscapeMode::Attribute, '"') => Some("&quot;"),
        (EscapeMode::Attribute, '\t') => Some("&#9;"),
        (EscapeMode::Attribute, '\n') => Some("&#10;"),
        (_, '\r') => Some("&#13;"),
        _ => None,
    }
}

/// 📏️ Measures escaped byte and scalar widths with bounded scanning.
pub(crate) struct EscapeMeasure {
    mode: EscapeMode,
    position: usize,
    pub(crate) bytes: usize,
    pub(crate) characters: usize,
}

impl EscapeMeasure {
    pub(crate) fn new(mode: EscapeMode) -> Self {
        Self { mode, position: 0, bytes: 0, characters: 0 }
    }

    pub(crate) fn is_done(&self, input: &str) -> bool {
        self.position == input.len()
    }

    pub(crate) fn advance(&mut self, input: &str, budget: usize) -> Result<(), ()> {
        for _ in 0..budget {
            if !self.advance_one(input)? { break; }
        }
        Ok(())
    }

    pub(crate) fn advance_one(&mut self, input: &str) -> Result<bool, ()> {
        let Some(ch) = input[self.position..].chars().next() else { return Ok(false); };
        let (bytes, characters) = replacement(self.mode, ch).map_or((ch.len_utf8(), 1), |value| (value.len(), value.len()));
        let position = self.position.checked_add(ch.len_utf8()).ok_or(())?;
        let bytes = self.bytes.checked_add(bytes).ok_or(())?;
        let characters = self.characters.checked_add(characters).ok_or(())?;
        self.position = position;
        self.bytes = bytes;
        self.characters = characters;
        Ok(true)
    }

    pub(crate) fn reset_position(&mut self) { self.position = 0; }
}
