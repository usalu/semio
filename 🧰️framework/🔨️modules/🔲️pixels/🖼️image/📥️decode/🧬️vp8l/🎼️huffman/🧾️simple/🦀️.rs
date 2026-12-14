//! 🧾️ Incremental VP8L simple prefix-code descriptions after the simple-code flag.
//! See [RFC 9649 §3.7.2.1.1](https://www.rfc-editor.org/rfc/rfc9649.html#section-3.7.2.1.1).
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use std::mem::size_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimpleCodeError { Cancelled, Bounds, Truncated, Symbol }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SimpleCode { pub first: u16, pub second: Option<u16> }
/// 🪪️ Returns the roster length consumed by the ordinary canonical table builder.
impl SimpleCode { pub fn length_for(&self, symbol: u16) -> u8 { u8::from(symbol == self.first || self.second == Some(symbol)) } }
pub struct SimpleCodeTurn { pub progress: RetainedCloneProgress, pub outcome: Option<Result<SimpleCode, SimpleCodeError>> }
/// 🧵️ Borrows the exact immutable input and processes one least-significant-first bit per turn.
pub struct SimpleCodeCursor<'a> { source: &'a [u8], position: usize, end: usize, alphabet: u16, phase: u8, two: bool, width: u8, used: u8, value: u16, first: u16, outcome: Option<Result<SimpleCode, SimpleCodeError>> }
#[derive(Clone,Copy)]
pub(crate) struct SimpleCodeState{position:usize,end:usize,alphabet:u16,phase:u8,two:bool,width:u8,used:u8,value:u16,first:u16,outcome:Option<Result<SimpleCode,SimpleCodeError>>}
impl SimpleCodeState{pub(crate) fn capture(c:&SimpleCodeCursor<'_>)->Self{Self{position:c.position,end:c.end,alphabet:c.alphabet,phase:c.phase,two:c.two,width:c.width,used:c.used,value:c.value,first:c.first,outcome:c.outcome}}pub(crate) fn bind(self,source:&[u8])->SimpleCodeCursor<'_>{SimpleCodeCursor{source,position:self.position,end:self.end,alphabet:self.alphabet,phase:self.phase,two:self.two,width:self.width,used:self.used,value:self.value,first:self.first,outcome:self.outcome}}}
impl<'a> SimpleCodeCursor<'a> {
    /// 🎟️ Starts immediately after the simple-code discriminator bit.
    pub fn admit(source: &'a [u8], start: usize, end: usize, alphabet: u16, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, SimpleCodeError>, ValueError> {
        if cancelled { return Ok(Err(SimpleCodeError::Cancelled)); }
        if alphabet == 0 || usize::from(alphabet) > super::VP8L_MAX_SYMBOLS || start > end || end / 8 > source.len() || (end / 8 == source.len() && end % 8 != 0) { return Ok(Err(SimpleCodeError::Bounds)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        let cursor = Self { source, position:start, end, alphabet, phase:0, two:false, width:0, used:0, value:0, first:0, outcome:None };
        Ok(Ok(Some((cursor, RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }))))
    }
    pub fn position_bits(&self) -> usize { self.position }
    pub fn outcome(&self) -> Option<Result<SimpleCode, SimpleCodeError>> { self.outcome }
    /// ▶️ Pays one input bit and fixed state transition; denied and cancelled turns are inert.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<SimpleCodeTurn>, SimpleCodeError>, ValueError> {
        if cancelled { return Ok(Err(SimpleCodeError::Cancelled)); }
        if self.outcome.is_some() { return Ok(Ok(None)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 2 || !effect.performed(2)? { return Ok(Ok(None)); }
        if self.position == self.end { self.outcome = Some(Err(SimpleCodeError::Truncated)); }
        else {
            let bit = super::super::source_bit(self.source, self.position).expect("admitted simple-code bit extent");
            self.position += 1;
            match self.phase {
                0 => { self.two = bit; self.phase = 1; },
                1 => { self.width = if bit {8} else {1}; self.phase = 2; },
                2 | 3 => {
                    self.value |= u16::from(bit) << self.used; self.used += 1;
                    if self.used == self.width {
                        if self.value >= self.alphabet { self.outcome = Some(Err(SimpleCodeError::Symbol)); }
                        else if self.phase == 2 {
                            self.first = self.value;
                            if self.two { self.phase = 3; self.width = 8; self.value = 0; self.used = 0; }
                            else { self.outcome = Some(Ok(SimpleCode { first:self.first, second:None })); }
                        } else { self.outcome = Some(Ok(SimpleCode { first:self.first, second:(self.value != self.first).then_some(self.value) })); }
                    }
                },
                _ => unreachable!(),
            }
        }
        Ok(Ok(Some(SimpleCodeTurn { progress:RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }, outcome:self.outcome })))
    }
}

/// 📋️ Fills a caller-owned code-length roster incrementally for the canonical table owner.
pub struct SimpleRosterWriter<'a> { destination: &'a mut [u8], code: SimpleCode, index: usize }
#[derive(Clone,Copy)]
pub(crate) struct SimpleRosterState { code:SimpleCode,index:usize }
impl SimpleRosterState {
    pub(crate) fn capture(writer:&SimpleRosterWriter<'_>)->Self{Self{code:writer.code,index:writer.index}}
    pub(crate) fn bind(self,destination:&mut [u8])->SimpleRosterWriter<'_>{SimpleRosterWriter{destination,code:self.code,index:self.index}}
}
impl<'a> SimpleRosterWriter<'a> {
    /// 🎟️ Pins the destination; no byte is written until a funded turn.
    pub fn admit(destination: &'a mut [u8], code: SimpleCode, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, SimpleCodeError>, ValueError> {
        if cancelled { return Ok(Err(SimpleCodeError::Cancelled)); }
        if destination.len() > super::VP8L_MAX_SYMBOLS || usize::from(code.first) >= destination.len() || code.second.is_some_and(|symbol| usize::from(symbol) >= destination.len()) { return Ok(Err(SimpleCodeError::Bounds)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        Ok(Ok(Some((Self { destination, code, index:0 }, RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }))))
    }
    pub fn complete(&self) -> bool { self.index == self.destination.len() }
    /// ▶️ Pays one destination byte and cursor transition before mutation.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<RetainedCloneProgress>, SimpleCodeError>, ValueError> {
        if cancelled { return Ok(Err(SimpleCodeError::Cancelled)); }
        if self.complete() { return Ok(Ok(None)); }
        let bytes = size_of::<usize>() + 1; let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 2 || !effect.performed(2)? { return Ok(Ok(None)); }
        self.destination[self.index] = self.code.length_for(self.index as u16); self.index += 1;
        Ok(Ok(Some(RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() })))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
