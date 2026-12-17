#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TagPhase { Open, NameStart, Name, Between, AttrStart, AttrName, Equals, Quote, Value, Slash, Done }

/// 🏷️ An allocation-free lexical item borrowing ranges from the original XML source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum XmlTagItem {
    Name { start: usize, end: usize },
    Attribute { name_start: usize, name_end: usize, value_start: usize, value_end: usize },
    End { end: usize, empty: bool },
}

/// 🧵️ A pending start tag whose source ranges remain resident until explicitly acknowledged.
pub struct XmlTagCapture {
    start: usize,
    source_pointer: usize,
    source_length: usize,
    pos: usize,
    phase: TagPhase,
    name_start: usize,
    name_end: usize,
    value_start: usize,
    quote: u8,
    pending: Option<XmlTagItem>,
}

impl XmlTagCapture {
    /// 🌱️ Begins capture at an opening angle bracket without consuming the document cursor.
    fn new(start: usize, source: &str) -> Self {
        Self { start, source_pointer: source.as_ptr() as usize, source_length: source.len(), pos: start, phase: TagPhase::Open, name_start: 0, name_end: 0, value_start: 0, quote: 0, pending: None }
    }

    /// 📍️ Returns the scanning position relative to the original source.
    pub fn position(&self) -> usize { self.pos }

    /// 🎁️ Returns the current item until its owner acknowledges it.
    pub fn pending(&self) -> Option<XmlTagItem> { self.pending }

    /// 📬️ Acknowledges one item after its original owner has retained it.
    pub fn acknowledge(&mut self) -> Option<XmlTagItem> { self.pending.take() }

    /// ⏱️ Examines at most one source scalar or state transition, without allocating.
    pub fn step(&mut self, source: &str) -> Result<Option<XmlTagItem>, &'static str> {
        if let Some(item) = self.pending { return Ok(Some(item)); }
        if self.pos > source.len() || !source.is_char_boundary(self.pos) { return Err("invalid tag position"); }
        let byte = source.as_bytes().get(self.pos).copied();
        let name_start = |b: u8| b == b':' || b == b'_' || b.is_ascii_alphabetic();
        let name_char = |b: u8| name_start(b) || b.is_ascii_digit() || b == b'-' || b == b'.';
        let item = match self.phase {
            TagPhase::Open => {
                if byte != Some(b'<') { return Err("expected element start"); }
                self.pos += 1; self.phase = TagPhase::NameStart; None
            }
            TagPhase::NameStart | TagPhase::AttrStart => {
                if !byte.is_some_and(name_start) { return Err("expected XML name"); }
                self.name_start = self.pos; self.pos += 1;
                self.phase = if self.phase == TagPhase::NameStart { TagPhase::Name } else { TagPhase::AttrName }; None
            }
            TagPhase::Name | TagPhase::AttrName => {
                if byte.is_some_and(name_char) { self.pos += 1; None }
                else {
                    self.name_end = self.pos;
                    if self.phase == TagPhase::Name {
                        self.phase = TagPhase::Between;
                        Some(XmlTagItem::Name { start: self.name_start, end: self.name_end })
                    } else { self.phase = TagPhase::Equals; None }
                }
            }
            TagPhase::Between => match byte {
                Some(b) if b.is_ascii_whitespace() => { self.pos += 1; None }
                Some(b'>') => { self.pos += 1; self.phase = TagPhase::Done; Some(XmlTagItem::End { end: self.pos, empty: false }) }
                Some(b'/') => { self.pos += 1; self.phase = TagPhase::Slash; None }
                Some(_) => { self.phase = TagPhase::AttrStart; None }
                None => return Err("expected > or />"),
            },
            TagPhase::Equals => match byte {
                Some(b) if b.is_ascii_whitespace() => { self.pos += 1; None }
                Some(b'=') => { self.pos += 1; self.phase = TagPhase::Quote; None }
                _ => return Err("expected = in attribute"),
            },
            TagPhase::Quote => match byte {
                Some(b) if b.is_ascii_whitespace() => { self.pos += 1; None }
                Some(b @ (b'\"' | 39)) => { self.quote = b; self.pos += 1; self.value_start = self.pos; self.phase = TagPhase::Value; None }
                _ => return Err("attribute value must be quoted"),
            },
            TagPhase::Value => match byte {
                Some(b) if b == self.quote => {
                    let end = self.pos; self.pos += 1; self.phase = TagPhase::Between;
                    Some(XmlTagItem::Attribute { name_start: self.name_start, name_end: self.name_end, value_start: self.value_start, value_end: end })
                }
                Some(_) => { self.pos += source[self.pos..].chars().next().unwrap().len_utf8(); None }
                None => return Err("unclosed attribute value"),
            },
            TagPhase::Slash => {
                if byte != Some(b'>') { return Err("expected > or />"); }
                self.pos += 1; self.phase = TagPhase::Done; Some(XmlTagItem::End { end: self.pos, empty: true })
            }
            TagPhase::Done => return Err("tag capture already completed"),
        };
        self.pending = item;
        Ok(item)
    }

    /// 📐️ Returns the original opening position for the pending start tag.
    pub fn start(&self) -> usize { self.start }

    fn identity(&self) -> (usize, usize, usize) { (self.source_pointer, self.source_length, self.start) }

    fn belongs_to(&self, source: &str) -> bool { self.source_pointer == source.as_ptr() as usize && self.source_length == source.len() }
}

/// 🚦️ One guarded document turn or one retained start-tag lexical item.
pub enum XmlTagCaptureTurn { Advanced(XmlStackAdvance), Denied, Scanned, Item(XmlTagItem), Malformed(&'static str) }

/// 🛑️ A parser failure or a refusal of the capture authority.
pub enum XmlTagCaptureError { Parser(String), Funding(semio_framework_value::ValueError) }
