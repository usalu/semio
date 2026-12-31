//! 🧾️ Bounded private construction for editable Photoshop transactions.
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::retained_clone_grant_admits;
use semio_s_artifact_stdio_psd_document_pixels::{PsdNameEncoding, PsdSemanticName};
#[cfg(test)]
use semio_s_artifact_stdio_psd::PsdSourceSpan;
use std::mem::size_of;

/// 🚫️ Refusal retains the private name allocation for controlled retirement.
#[derive(Debug)]
pub enum RasterPsdNameError { Extent, Encoding, Capacity, Incomplete, Stopped, Authority(ValueError) }

impl From<ValueError> for RasterPsdNameError {
    fn from(error: ValueError) -> Self { Self::Authority(error) }
}

/// 🏷️ Decodes one validated source-backed name without a batch copy.
#[derive(semio_framework_value::RetireOwned)]
pub struct RasterPsdNameWork {
    name: PsdSemanticName,
    at: usize,
    capacity: usize,
    text: String,
    reserved: bool,
    stopped: bool,
}

impl RasterPsdNameWork {
    /// 📐️ Validates the source span without allocating.
    pub fn new(name: PsdSemanticName, source_len: usize) -> Result<Self, RasterPsdNameError> {
        let span = name.span;
        let length = span.end.checked_sub(span.start).filter(|_| span.end <= source_len).ok_or(RasterPsdNameError::Extent)?;
        let capacity = match name.encoding {
            PsdNameEncoding::Ascii => length,
            PsdNameEncoding::Utf16Be if length % 2 == 0 => (length / 2).checked_mul(3).ok_or(RasterPsdNameError::Capacity)?,
            PsdNameEncoding::Utf16Be => return Err(RasterPsdNameError::Encoding),
        };
        Ok(Self { name, at: span.start, capacity, text: String::new(), reserved: false, stopped: false })
    }

    /// 🔢️ Reports the number of source bytes consumed.
    pub fn position(&self) -> usize { self.at - self.name.span.start }

    /// ✅️ Reports a complete private string awaiting transfer.
    pub fn is_ready(&self) -> bool { self.reserved && self.at == self.name.span.end && !self.stopped }

    /// ⛽️ Quotes the next reservation, character, or string transfer.
    pub fn next_demand(&self) -> RetirementDemand {
        if self.stopped { return RetirementDemand::default() }
        let (copy_bytes, capacity_bytes) = if !self.reserved { (size_of::<String>(), self.capacity) }
            else if self.is_ready() { (size_of::<String>(), 0) } else { (8, 0) };
        RetirementDemand { copy_bytes, capacity_bytes, depth: 2, ..Default::default() }
    }

    /// ▶️ Reserves once or decodes one complete character under the original grant.
    pub fn advance(&mut self, source: &[u8], effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, RasterPsdNameError> {
        if self.stopped { return Err(RasterPsdNameError::Stopped) }
        if self.is_ready() { return Ok(RetainedCloneProgress::default()) }
        if source.len() < self.name.span.end { return Err(RasterPsdNameError::Extent) }
        let demand = self.next_demand();
        let grant = effect.grant();
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand)
            || (demand.capacity_bytes != 0 && effect.actual().is_some()) || !effect.performed(1)? {
            return Ok(RetainedCloneProgress::default());
        }
        if !self.reserved {
            self.text.try_reserve_exact(self.capacity).map_err(|_| RasterPsdNameError::Capacity)?;
            let capacity = self.text.capacity();
            if capacity != 0 { *effect.actual() = Some(capacity); }
            self.reserved = true;
            if capacity > grant.maximum_capacity_bytes { self.stopped = true; return Err(RasterPsdNameError::Capacity) }
            return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() });
        }
        let (character, count) = match self.name.encoding {
            PsdNameEncoding::Ascii => {
                let byte = source[self.at];
                if !byte.is_ascii() || byte == 0 { return Err(RasterPsdNameError::Encoding) }
                (char::from(byte), 1)
            }
            PsdNameEncoding::Utf16Be => {
                let unit = u16::from_be_bytes([source[self.at], source[self.at + 1]]);
                if (0xd800..=0xdbff).contains(&unit) {
                    if self.at + 4 > self.name.span.end { return Err(RasterPsdNameError::Encoding) }
                    let low = u16::from_be_bytes([source[self.at + 2], source[self.at + 3]]);
                    if !(0xdc00..=0xdfff).contains(&low) { return Err(RasterPsdNameError::Encoding) }
                    let scalar = 0x10000 + ((u32::from(unit) - 0xd800) << 10) + u32::from(low) - 0xdc00;
                    (char::from_u32(scalar).ok_or(RasterPsdNameError::Encoding)?, 4)
                } else {
                    (char::from_u32(u32::from(unit)).filter(|c| *c != '\0').ok_or(RasterPsdNameError::Encoding)?, 2)
                }
            }
        };
        self.text.push(character);
        self.at += count;
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })
    }

    /// 📤️ Moves the finished string under the original grant.
    pub fn take(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(String, RetainedCloneProgress)>, RasterPsdNameError> {
        if self.stopped { return Err(RasterPsdNameError::Stopped) }
        if !self.is_ready() { return Err(RasterPsdNameError::Incomplete) }
        let demand = self.next_demand();
        let grant = effect.grant();
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, demand) || !effect.performed(1)? { return Ok(None) }
        self.stopped = true;
        Ok(Some((std::mem::take(&mut self.text), RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }

    /// 🛑️ Stops decoding while preserving the name for funded retirement.
    pub fn cancel(&mut self) { self.stopped = true; }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;

#[path = "🖼️decode/🦀️.rs"]
mod decode;
pub use decode::*;

#[path = "📦️batch/🦀️.rs"]
mod batch;
pub use batch::*;
