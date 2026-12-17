//! 🧭 Incremental reference-span recognizer staged against the shared formula translator.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RefResult { Pending, Reject, Match { end: usize }, QualifierRequired { colon: usize, end: usize } }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind { Row, Column }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Phase { Start, FirstStart, First, SecondStart, Second, End, RangeDollar, Done }
#[derive(Debug)]
pub struct ReferenceCursor { at: usize, phase: Phase, first: Option<Kind>, second: Option<Kind>, first_end: usize, first_colon: bool }
impl ReferenceCursor {
    /// 🌱 Begins at a candidate byte boundary held by the original lexical cursor.
    pub fn new(start: usize) -> Self { Self { at: start, phase: Phase::Start, first: None, second: None, first_end: start, first_colon: false } }
    /// 📍 Returns state for funded retry witnesses.
    pub fn position(&self) -> usize { self.at }
    /// ⏭️ Examines at most one scalar and advances at most one byte.
    pub fn step(&mut self, source: &str) -> Option<RefResult> {
        if self.at > source.len() || !source.is_char_boundary(self.at) { return None; }
        let ch = source[self.at..].chars().next();
        let digit = |c: char| c.is_ascii_digit();
        let letter = |c: char| c.is_ascii_alphabetic();
        let done = |this: &mut Self, result| { this.phase = Phase::Done; Some(result) };
        match self.phase {
            Phase::Start => {
                self.phase = Phase::FirstStart;
                if ch == Some('$') { self.at += 1; }
                Some(RefResult::Pending)
            }
            Phase::FirstStart => match ch {
                Some(c) if digit(c) => { self.first = Some(Kind::Row); self.phase = Phase::First; Some(RefResult::Pending) }
                Some(c) if letter(c) => { self.first = Some(Kind::Column); self.phase = Phase::First; Some(RefResult::Pending) }
                _ => done(self, RefResult::Reject),
            },
            Phase::First => {
                if ch.is_some_and(|c| match self.first { Some(Kind::Row) => digit(c), Some(Kind::Column) => letter(c), _ => false }) {
                    self.at += 1;
                    return Some(RefResult::Pending);
                }
                self.first_end = self.at;
                self.first_colon = ch == Some(':');
                if self.first == Some(Kind::Row) {
                    if !self.first_colon { return done(self, RefResult::Reject); }
                    self.at += 1;
                    self.second = Some(Kind::Row);
                } else if self.first_colon {
                    self.at += 1;
                    self.second = Some(Kind::Column);
                } else {
                    self.second = Some(Kind::Row);
                }
                self.phase = Phase::SecondStart;
                Some(RefResult::Pending)
            }
            Phase::SecondStart => {
                if ch == Some('$') { self.at += 1; self.phase = Phase::Second; return Some(RefResult::Pending); }
                self.phase = Phase::Second;
                Some(RefResult::Pending)
            }
            Phase::Second => {
                let accept = ch.is_some_and(|c| match self.second { Some(Kind::Row) => digit(c), Some(Kind::Column) => letter(c), _ => false });
                if accept {
                    self.at += 1;
                    self.phase = Phase::End;
                    Some(RefResult::Pending)
                } else {
                    done(self, RefResult::Reject)
                }
            }
            Phase::End => {
                if ch.is_some_and(|c| match self.second { Some(Kind::Row) => digit(c), Some(Kind::Column) => letter(c), _ => false }) {
                    self.at += 1;
                    return Some(RefResult::Pending);
                }
                if ch.is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '(' | '!' | '.' | '[')) {
                    return done(self, RefResult::Reject);
                }
                if self.first == Some(Kind::Column) && self.first_colon && ch == Some('$') {
                    self.at += 1; self.phase = Phase::RangeDollar; return Some(RefResult::Pending);
                }
                if self.first == Some(Kind::Column) && self.first_colon && ch.is_some_and(digit) { return done(self, RefResult::Reject); }
                if self.first == Some(Kind::Column) && !self.first_colon && ch == Some(':') {
                    self.phase = Phase::Done;
                    return Some(RefResult::QualifierRequired { colon: self.at, end: self.at });
                }
                done(self, RefResult::Match { end: self.at })
            }
            Phase::RangeDollar => {
                let end = self.at - 1;
                done(self, if ch.is_some_and(digit) { RefResult::Reject } else { RefResult::Match { end } })
            }
            Phase::Done => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum QualifierPhase { Start, Word, Quote, QuoteEscape, QuotedEnd, Bracket(usize), BracketEscape(usize), BracketName, BracketSecond, Done }
#[derive(Debug)]
pub struct QualifierCursor { at: usize, phase: QualifierPhase, name_start: usize }
impl QualifierCursor {
    /// 🌱 Begins immediately after a colon following a cell reference.
    pub fn new(colon: usize) -> Option<Self> { Some(Self { at: colon.checked_add(1)?, phase: QualifierPhase::Start, name_start: 0 }) }
    /// ⏭️ Resolves whether the production matcher rejects a preceding 3-D sheet qualifier.
    pub fn step(&mut self, source: &str) -> Option<Option<bool>> {
        if self.at > source.len() || !source.is_char_boundary(self.at) { return None; }
        let mut chars = source[self.at..].chars();
        let ch = chars.next(); let next = chars.next();
        let advance = |this: &mut Self, c: char| { this.at += c.len_utf8(); };
        let finish = |this: &mut Self, value: bool| { this.phase = QualifierPhase::Done; Some(Some(value)) };
        let word = |c: char| c.is_alphanumeric() || matches!(c, '_' | '.');
        let name = |c: char| !c.is_whitespace() && !matches!(c, '!' | ':' | ',' | ';' | '^' | '*' | '/' | '+' | '-' | '&' | '=' | '<' | '>' | '%' | '[' | ']' | '{' | '}' | '(' | ')' | '\'' | '"' | '\\' | '?');
        match self.phase {
            QualifierPhase::Start => match ch {
                Some('[') => { self.at += 1; self.phase = QualifierPhase::Bracket(1); Some(None) }
                Some('\'') => { self.at += 1; self.phase = QualifierPhase::Quote; Some(None) }
                _ => { self.name_start = self.at; self.phase = QualifierPhase::Word; Some(None) }
            },
            QualifierPhase::Word => match ch {
                Some(c) if word(c) => { advance(self,c); Some(None) }
                _ => { let matched = self.at > self.name_start && ch == Some('!'); finish(self, matched) },
            },
            QualifierPhase::Quote => match ch {
                Some('\'') if next == Some('\'') => { self.at += 1; self.phase = QualifierPhase::QuoteEscape; Some(None) }
                Some('\'') => { self.at += 1; self.phase = QualifierPhase::QuotedEnd; Some(None) }
                Some(c) => { advance(self,c); Some(None) }
                None => finish(self,false),
            },
            QualifierPhase::QuoteEscape => { self.at += 1; self.phase = QualifierPhase::Quote; Some(None) },
            QualifierPhase::QuotedEnd => finish(self, ch == Some('!')),
            QualifierPhase::Bracket(depth) => match ch {
                Some('\'') if matches!(next, Some('[' | ']' | '\'')) => { self.at += 1; self.phase = QualifierPhase::BracketEscape(depth); Some(None) }
                Some('[') => { self.at += 1; self.phase = QualifierPhase::Bracket(depth.checked_add(1)?); Some(None) }
                Some(']') if depth == 1 => { self.at += 1; self.name_start = self.at; self.phase = QualifierPhase::BracketName; Some(None) }
                Some(']') => { self.at += 1; self.phase = QualifierPhase::Bracket(depth - 1); Some(None) }
                Some(c) => { advance(self,c); Some(None) }
                None => finish(self,false),
            },
            QualifierPhase::BracketEscape(depth) => { let c = ch?; advance(self,c); self.phase = QualifierPhase::Bracket(depth); Some(None) },
            QualifierPhase::BracketName => match ch {
                Some(c) if name(c) => { advance(self,c); Some(None) }
                Some(':') if self.at > self.name_start => { self.at += 1; self.phase = QualifierPhase::BracketSecond; Some(None) }
                _ => finish(self, ch == Some('!')),
            },
            QualifierPhase::BracketSecond => match ch {
                Some(c) if name(c) => { advance(self,c); Some(None) }
                _ => finish(self, ch == Some('!')),
            },
            QualifierPhase::Done => None,
        }
    }
}
