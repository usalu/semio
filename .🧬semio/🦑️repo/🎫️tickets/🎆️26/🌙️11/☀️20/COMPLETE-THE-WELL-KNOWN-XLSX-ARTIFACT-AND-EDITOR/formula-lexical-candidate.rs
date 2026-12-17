//! 🧭 Incremental lexical boundary candidate for the existing XLSX formula translator.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LexMode { Code, Word, Quote(char), QuoteEscape(char), Bracket(usize), BracketEscape(usize), Candidate, RejectOne }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LexEvent { Copy { start: usize, end: usize }, Candidate { start: usize }, End }
#[derive(Debug)]
pub struct FormulaLexCursor { at: usize, previous: Option<char>, mode: LexMode }
impl Default for FormulaLexCursor {
    fn default() -> Self { Self { at: 0, previous: None, mode: LexMode::Code } }
}
impl FormulaLexCursor {
    /// 📍 Returns the byte boundary and lexical state for custody and denial checks.
    pub fn state(&self) -> (usize, LexMode) { (self.at, self.mode) }
    /// ⏭️ Inspects at most the current and next scalar; the caller must authorize every turn.
    pub fn next(&mut self, source: &str) -> Option<LexEvent> {
        if self.at > source.len() || !source.is_char_boundary(self.at) || self.mode == LexMode::Candidate { return None; }
        let mut chars = source[self.at..].chars();
        let Some(ch) = chars.next() else { return Some(LexEvent::End); };
        let next = chars.next();
        if self.mode == LexMode::Word && !(ch.is_alphanumeric() || matches!(ch, '_' | '.')) { self.mode = LexMode::Code; }
        if self.mode == LexMode::Code {
            let boundary = self.previous.is_none_or(|c| !(c.is_alphanumeric() || matches!(c, '_' | '.' | '$')));
            if boundary && (ch == '$' || ch.is_ascii_alphanumeric()) {
                self.mode = LexMode::Candidate;
                return Some(LexEvent::Candidate { start: self.at });
            }
        }
        let start = self.at;
        self.at += ch.len_utf8();
        self.previous = Some(ch);
        self.mode = match self.mode {
            LexMode::Code if ch == '"' || ch == '\'' => LexMode::Quote(ch),
            LexMode::Code if ch == '[' => LexMode::Bracket(1),
            LexMode::Code if ch.is_alphanumeric() || matches!(ch, '_' | '.') => LexMode::Word,
            LexMode::Quote(q) if ch == q && next == Some(q) => LexMode::QuoteEscape(q),
            LexMode::Quote(q) if ch == q => LexMode::Code,
            LexMode::QuoteEscape(q) => LexMode::Quote(q),
            LexMode::Bracket(depth) if ch == '\'' && matches!(next, Some('[' | ']' | '\'')) => LexMode::BracketEscape(depth),
            LexMode::Bracket(depth) if ch == '[' => LexMode::Bracket(depth + 1),
            LexMode::Bracket(1) if ch == ']' => LexMode::Code,
            LexMode::Bracket(depth) if ch == ']' => LexMode::Bracket(depth - 1),
            LexMode::BracketEscape(depth) => LexMode::Bracket(depth),
            LexMode::RejectOne => LexMode::Code,
            mode => mode,
        };
        Some(LexEvent::Copy { start, end: self.at })
    }
    /// 🔁 Rejects a candidate without consuming it, matching the original word fallback.
    pub fn reject_candidate(&mut self, source: &str) -> bool {
        if self.mode != LexMode::Candidate { return false; }
        let Some(ch) = source.get(self.at..).and_then(|s| s.chars().next()) else { return false; };
        self.mode = if ch.is_alphanumeric() || matches!(ch, '_' | '.') { LexMode::Word } else { LexMode::RejectOne };
        true
    }
    /// 🎟 Commits an independently authenticated reference span; scanning resumes at its end.
    pub fn accept_candidate(&mut self, source: &str, end: usize) -> bool {
        if self.mode != LexMode::Candidate || end <= self.at || end > source.len() || !source.is_char_boundary(end) { return false; }
        self.previous = source[self.at..end].chars().next_back();
        self.at = end;
        self.mode = LexMode::Code;
        true
    }
}
