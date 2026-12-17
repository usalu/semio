//! 🧮 Bounded numeric translation of a recognized XLSX formula reference.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Kind { Column, Row }
#[derive(Clone, Copy, Debug)]
struct Part { kind: Kind, absolute: bool, value: u64, length: usize, overflow: bool }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AsciiToken { bytes: [u8; 32], len: u8 }
impl AsciiToken {
    /// 📍 Returns the exact number of ASCII output bytes.
    pub fn len(&self) -> usize { self.len as usize }
    /// 🔤 Reads at most one output byte for a separately funded emitter.
    pub fn byte(&self, at: usize) -> Option<u8> { (at < self.len()).then(|| self.bytes[at]) }
    fn push(&mut self, byte: u8) { self.bytes[self.len()] = byte; self.len += 1; }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SemanticStep { Pending, Ready(AsciiToken), Invalid }
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Phase { Scan, Prepare, FirstShift, SecondShift, First, Separator, Second, Error, Deliver, Done }
#[derive(Debug)]
pub struct ReferenceSemantic {
    at: usize, end: usize, row_delta: i64, col_delta: i64,
    parts: [Option<Part>; 2], count: usize, absolute: bool, colon: bool,
    phase: Phase, shifted: [u32; 2], offset: usize, output: AsciiToken,
}
impl ReferenceSemantic {
    /// 🌱 Begins a semantic pass over a previously recognized original reference span.
    pub fn new(start: usize, end: usize, row_delta: i64, col_delta: i64) -> Self {
        Self { at: start, end, row_delta, col_delta, parts: [None, None], count: 0, absolute: false, colon: false,
            phase: Phase::Scan, shifted: [0; 2], offset: 0, output: AsciiToken { bytes: [0; 32], len: 0 } }
    }
    /// 📏 Reports source and token progress for the owner and denial checks.
    pub fn progress(&self) -> (usize, usize) { (self.at, self.output.len()) }
    /// ⏭️ Consumes at most one source or output ASCII scalar per turn.
    pub fn step(&mut self, source: &str) -> SemanticStep {
        if self.at > self.end || self.end > source.len() || !source.is_char_boundary(self.at) || !source.is_char_boundary(self.end) { return SemanticStep::Invalid; }
        match self.phase {
            Phase::Scan => {
                if self.at == self.end { self.phase = Phase::Prepare; return SemanticStep::Pending; }
                let b = source.as_bytes()[self.at];
                if b == b'$' {
                    if self.absolute { return SemanticStep::Invalid; }
                    self.absolute = true; self.at += 1; return SemanticStep::Pending;
                }
                if b == b':' {
                    if self.colon || self.count != 1 || self.absolute { return SemanticStep::Invalid; }
                    self.colon = true; self.at += 1; return SemanticStep::Pending;
                }
                let (kind, digit) = if b.is_ascii_alphabetic() { (Kind::Column, u64::from(b.to_ascii_uppercase() - b'A' + 1)) }
                    else if b.is_ascii_digit() { (Kind::Row, u64::from(b - b'0')) }
                    else { return SemanticStep::Invalid };
                if self.count == 0 || self.colon && self.count == 1 || self.parts[self.count - 1].is_some_and(|p| p.kind != kind) {
                    if self.count == 2 { return SemanticStep::Invalid; }
                    self.parts[self.count] = Some(Part { kind, absolute: self.absolute, value: 0, length: 0, overflow: false });
                    self.count += 1; self.absolute = false;
                } else if self.absolute { return SemanticStep::Invalid; }
                let p = self.parts[self.count - 1].as_mut().unwrap();
                p.length = match p.length.checked_add(1) { Some(n) => n, None => return SemanticStep::Invalid };
                match p.value.checked_mul(if kind == Kind::Column { 26 } else { 10 }).and_then(|n| n.checked_add(digit)) {
                    Some(n) => p.value = n,
                    None => p.overflow = true,
                }
                self.at += 1; SemanticStep::Pending
            }
            Phase::Prepare => {
                if self.absolute || self.count != 2 || self.parts.iter().any(Option::is_none) { return SemanticStep::Invalid; }
                let first = self.parts[0].unwrap(); let second = self.parts[1].unwrap();
                if self.colon && first.kind != second.kind || !self.colon && (first.kind != Kind::Column || second.kind != Kind::Row) { return SemanticStep::Invalid; }
                self.phase = Phase::FirstShift;
                SemanticStep::Pending
            }
            Phase::FirstShift | Phase::SecondShift => {
                let index = usize::from(self.phase == Phase::SecondShift);
                match shift(self.parts[index].unwrap(), self.row_delta, self.col_delta) {
                    Some(value) => { self.shifted[index] = value; self.phase = if index == 0 { Phase::SecondShift } else { Phase::First }; }
                    None => self.phase = Phase::Error,
                }
                SemanticStep::Pending
            }
            Phase::First | Phase::Second => {
                let index = usize::from(self.phase == Phase::Second);
                let part = self.parts[index].unwrap();
                if let Some(byte) = part_byte(part, self.shifted[index], self.offset) {
                    self.output.push(byte); self.offset += 1;
                } else {
                    self.offset = 0;
                    self.phase = if index == 0 && self.colon { Phase::Separator } else if index == 0 { Phase::Second } else { Phase::Deliver };
                }
                SemanticStep::Pending
            }
            Phase::Separator => { self.output.push(b':'); self.phase = Phase::Second; SemanticStep::Pending }
            Phase::Error => {
                if let Some(byte) = b"#REF!".get(self.offset) { self.output.push(*byte); self.offset += 1; }
                else { self.phase = Phase::Deliver; }
                SemanticStep::Pending
            }
            Phase::Deliver => { self.phase = Phase::Done; SemanticStep::Ready(self.output) }
            Phase::Done => SemanticStep::Invalid,
        }
    }
}
fn shift(part: Part, row_delta: i64, col_delta: i64) -> Option<u32> {
    if part.overflow { return None; }
    let (n, delta, max, min) = match part.kind {
        Kind::Column => { if part.length > 3 || part.value == 0 || part.value > 16_384 { return None; } (i64::try_from(part.value - 1).ok()?, col_delta, 16_383, 0) }
        Kind::Row => { if part.value == 0 || part.value > 1_048_576 { return None; } (i64::try_from(part.value).ok()?, row_delta, 1_048_576, 1) }
    };
    let n = if part.absolute { n } else { n.checked_add(delta)? };
    (min..=max).contains(&n).then_some(n as u32)
}
fn part_byte(part: Part, value: u32, at: usize) -> Option<u8> {
    if part.absolute && at == 0 { return Some(b'$'); }
    let at = at.checked_sub(usize::from(part.absolute))?;
    match part.kind {
        Kind::Column => {
            let (n, width) = if value < 26 { (value, 1) } else if value < 702 { (value - 26, 2) } else { (value - 702, 3) };
            let divisor = match (width, at) { (1, 0) | (2, 1) | (3, 2) => 1, (2, 0) | (3, 1) => 26, (3, 0) => 676, _ => return None };
            Some(b'A' + ((n / divisor) % 26) as u8)
        }
        Kind::Row => {
            let width = if value >= 1_000_000 { 7 } else if value >= 100_000 { 6 } else if value >= 10_000 { 5 } else if value >= 1_000 { 4 } else if value >= 100 { 3 } else if value >= 10 { 2 } else { 1 };
            if at >= width { return None; }
            let divisor = match width - at { 7 => 1_000_000, 6 => 100_000, 5 => 10_000, 4 => 1_000, 3 => 100, 2 => 10, _ => 1 };
            Some(b'0' + ((value / divisor) % 10) as u8)
        }
    }
}
