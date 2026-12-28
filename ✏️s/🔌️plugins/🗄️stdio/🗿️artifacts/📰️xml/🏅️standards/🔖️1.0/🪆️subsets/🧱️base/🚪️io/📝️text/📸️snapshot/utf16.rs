//! 🔤️ A bounded UTF-16 byte decoder for XML input, independent of storage and scheduling.

#[path = "utf16-write.rs"]
mod write;
pub use write::Utf16Write;
#[path = "utf16-owned.rs"]
mod owned;
pub use owned::Utf16OwnedWork;

/// 🧭️ Byte order of the encoded UTF-16 units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Utf16Order { Little, Big }

/// 🚫️ Refusal or backpressure while reading UTF-16.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Utf16Error { OutputPending, OddLength, UnpairedSurrogate, OutputLimit, Finished }

/// 🔤️ Holds at most one byte, one surrogate and one decoded scalar; it allocates nothing.
#[derive(Clone, Copy, Debug)]
pub struct Utf16Decoder {
    order: Utf16Order,
    byte: Option<u8>,
    high: Option<u16>,
    ready: Option<char>,
    finished: bool,
    failed: bool,
}

impl Utf16Decoder {
    /// 🆕️ Starts a decoder after the caller has identified the byte order and consumed any BOM.
    pub const fn new(order: Utf16Order) -> Self {
        Self { order, byte: None, high: None, ready: None, finished: false, failed: false }
    }

    /// ➕️ Consumes one byte; drain the previous scalar with `pop` before pushing again.
    pub fn push(&mut self, byte: u8) -> Result<(), Utf16Error> {
        if self.finished || self.failed { return Err(Utf16Error::Finished); }
        if self.ready.is_some() { return Err(Utf16Error::OutputPending); }
        let Some(first) = self.byte.take() else { self.byte = Some(byte); return Ok(()); };
        let unit = match self.order { Utf16Order::Little => u16::from_le_bytes([first, byte]), Utf16Order::Big => u16::from_be_bytes([first, byte]) };
        if let Some(high) = self.high.take() {
            if !(0xdc00..=0xdfff).contains(&unit) { self.failed = true; return Err(Utf16Error::UnpairedSurrogate); }
            let scalar = 0x10000 + ((u32::from(high) - 0xd800) << 10) + (u32::from(unit) - 0xdc00);
            self.ready = char::from_u32(scalar);
        } else if (0xd800..=0xdbff).contains(&unit) {
            self.high = Some(unit);
        } else if (0xdc00..=0xdfff).contains(&unit) {
            self.failed = true;
            return Err(Utf16Error::UnpairedSurrogate);
        } else {
            self.ready = char::from_u32(u32::from(unit));
        }
        Ok(())
    }

    /// 👁️ Lends the pending scalar so an output owner can quote its UTF-8 bytes before taking it.
    pub fn peek(&self) -> Option<char> { self.ready }

    /// 📤️ Takes one complete scalar, if available.
    pub fn pop(&mut self) -> Option<char> { self.ready.take() }

    /// 🏁️ Closes the stream after all scalars have been drained.
    pub fn finish(&mut self) -> Result<(), Utf16Error> {
        if self.finished || self.failed { return Err(Utf16Error::Finished); }
        if self.ready.is_some() { return Err(Utf16Error::OutputPending); }
        self.finished = true;
        if self.byte.is_some() { return Err(Utf16Error::OddLength); }
        if self.high.is_some() { return Err(Utf16Error::UnpairedSurrogate); }
        Ok(())
    }
}

/// 🔎️ Result of looking at the first four XML bytes without consuming them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Utf16Signature { NeedMore, Utf16 { order: Utf16Order, bom_bytes: usize }, Other }

/// 🧭️ Detects a UTF-16 BOM or XML byte pattern; incomplete prefixes request more bytes.
pub fn utf16_signature(prefix: &[u8], end: bool) -> Utf16Signature {
    use Utf16Order::{Big, Little};
    use Utf16Signature::{NeedMore, Other, Utf16};
    if prefix.len() < 2 { return if end { Other } else { NeedMore }; }
    match &prefix[..2] {
        [0xfe, 0xff] => Utf16 { order: Big, bom_bytes: 2 },
        [0xff, 0xfe] => {
            if prefix.len() < 4 && !end { NeedMore }
            else if prefix.starts_with(&[0xff, 0xfe, 0x00, 0x00]) { Other }
            else { Utf16 { order: Little, bom_bytes: 2 } }
        }
        [0x00, 0x3c] => Utf16 { order: Big, bom_bytes: 0 },
        [0x3c, 0x00] => {
            if prefix.len() < 4 && !end { NeedMore }
            else if prefix.starts_with(&[0x3c, 0x00, 0x00, 0x00]) { Other }
            else { Utf16 { order: Little, bom_bytes: 0 } }
        }
        _ => Other,
    }
}

/// 📏️ Measures exact UTF-8 output one source byte at a time without allocating an output buffer.
#[derive(Clone, Copy, Debug)]
pub struct Utf16Measure {
    decoder: Utf16Decoder,
    bytes: usize,
    maximum: usize,
    failed: bool,
}

impl Utf16Measure {
    /// 🆕️ Starts a measurement bounded by the caller's declared output ceiling.
    pub const fn new(order: Utf16Order, maximum: usize) -> Self {
        Self { decoder: Utf16Decoder::new(order), bytes: 0, maximum, failed: false }
    }

    /// ➕️ Inspects exactly one encoded byte and updates the eventual UTF-8 byte count.
    pub fn push(&mut self, byte: u8) -> Result<(), Utf16Error> {
        if self.failed { return Err(Utf16Error::Finished); }
        self.decoder.push(byte)?;
        if let Some(character) = self.decoder.pop() {
            match self.bytes.checked_add(character.len_utf8()) {
                Some(total) if total <= self.maximum => self.bytes = total,
                _ => { self.failed = true; return Err(Utf16Error::OutputLimit); }
            }
        }
        Ok(())
    }

    /// 🏁️ Closes the measurement and returns the exact allocation extent.
    pub fn finish(&mut self) -> Result<usize, Utf16Error> {
        if self.failed { return Err(Utf16Error::Finished); }
        self.decoder.finish()?;
        Ok(self.bytes)
    }
}
