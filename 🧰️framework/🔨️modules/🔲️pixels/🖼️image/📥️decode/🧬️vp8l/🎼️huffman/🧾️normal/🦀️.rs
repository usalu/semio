//! 🧾️ Funded VP8L normal code-length prelude and meta-tree roster.
//! See [RFC 9649 §3.7.2.1.2](https://www.rfc-editor.org/rfc/rfc9649.html#section-3.7.2.1.2).
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use std::mem::size_of;

#[path = "📋️roster/🦀️.rs"]
pub mod roster;

const ORDER: [usize; 19] = [17,18,0,1,2,3,4,5,16,6,7,8,9,10,11,12,13,14,15];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NormalPreludeError { Cancelled, Bounds, Truncated, SymbolLimit }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NormalPrelude { pub max_symbol: u16, pub end_bit: usize }
pub struct NormalPreludeTurn { pub progress: RetainedCloneProgress, pub outcome: Option<Result<NormalPrelude, NormalPreludeError>> }
/// 🧵️ Holds the exact immutable input and the nineteen code-length-tree lengths.
pub struct NormalPreludeCursor<'a> {
    source: &'a [u8], position: usize, end: usize, alphabet: u16, phase: u8,
    width: u8, used: u8, value: u32, count: u8, index: u8,
    lengths: [u8;19], outcome: Option<Result<NormalPrelude, NormalPreludeError>>,
}
#[derive(Clone,Copy)]
pub(crate) struct NormalPreludeState{position:usize,end:usize,alphabet:u16,phase:u8,width:u8,used:u8,value:u32,count:u8,index:u8,lengths:[u8;19],outcome:Option<Result<NormalPrelude,NormalPreludeError>>}
impl NormalPreludeState{pub(crate) fn capture(c:&NormalPreludeCursor<'_>)->Self{Self{position:c.position,end:c.end,alphabet:c.alphabet,phase:c.phase,width:c.width,used:c.used,value:c.value,count:c.count,index:c.index,lengths:c.lengths,outcome:c.outcome}}pub(crate) fn bind(self,source:&[u8])->NormalPreludeCursor<'_>{NormalPreludeCursor{source,position:self.position,end:self.end,alphabet:self.alphabet,phase:self.phase,width:self.width,used:self.used,value:self.value,count:self.count,index:self.index,lengths:self.lengths,outcome:self.outcome}}}
impl<'a> NormalPreludeCursor<'a> {
    /// 🎟️ Starts immediately after the normal-code discriminator bit.
    pub fn admit(source: &'a [u8], start: usize, end: usize, alphabet: u16, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, NormalPreludeError>, ValueError> {
        if cancelled { return Ok(Err(NormalPreludeError::Cancelled)); }
        if alphabet == 0 || usize::from(alphabet) > super::VP8L_MAX_SYMBOLS || start > end || end / 8 > source.len() || (end / 8 == source.len() && end % 8 != 0) { return Ok(Err(NormalPreludeError::Bounds)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < bytes as u64 || !effect.performed(bytes as u64)? { return Ok(Ok(None)); }
        let cursor = Self { source, position:start, end, alphabet, phase:0, width:4, used:0, value:0, count:0, index:0, lengths:[0;19], outcome:None };
        Ok(Ok(Some((cursor, RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }))))
    }
    pub fn position_bits(&self) -> usize { self.position }
    pub fn outcome(&self) -> Option<Result<NormalPrelude, NormalPreludeError>> { self.outcome }
    /// 🌳️ Borrows the completed roster directly for the funded canonical Huffman builder.
    pub fn meta_lengths(&self) -> Option<&[u8;19]> { if matches!(self.outcome, Some(Ok(_))) { Some(&self.lengths) } else { None } }
    /// ▶️ Pays one input bit and one bounded state update before mutation.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<NormalPreludeTurn>, NormalPreludeError>, ValueError> {
        if cancelled { return Ok(Err(NormalPreludeError::Cancelled)); }
        if self.outcome.is_some() { return Ok(Ok(None)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 2 || !effect.performed(2)? { return Ok(Ok(None)); }
        if self.position == self.end { self.outcome = Some(Err(NormalPreludeError::Truncated)); }
        else {
            let bit = super::super::source_bit(self.source, self.position).expect("admitted normal-code bit extent");
            self.position += 1;
            if self.phase == 2 {
                if bit { self.phase = 3; self.width = 3; }
                else { self.outcome = Some(Ok(NormalPrelude { max_symbol:self.alphabet, end_bit:self.position })); }
            } else {
                self.value |= u32::from(bit) << self.used; self.used += 1;
                if self.used == self.width {
                    match self.phase {
                        0 => { self.count = 4 + self.value as u8; self.phase = 1; self.width = 3; },
                        1 => { self.lengths[ORDER[usize::from(self.index)]] = self.value as u8; self.index += 1; if self.index == self.count { self.phase = 2; self.width = 1; } },
                        3 => { self.width = 2 + 2 * self.value as u8; self.phase = 4; },
                        4 => {
                            let count = self.value + 2;
                            self.outcome = Some(if count > u32::from(self.alphabet) { Err(NormalPreludeError::SymbolLimit) } else { Ok(NormalPrelude { max_symbol:count as u16, end_bit:self.position }) });
                        },
                        _ => unreachable!(),
                    }
                    self.used = 0; self.value = 0;
                }
            }
        }
        Ok(Ok(Some(NormalPreludeTurn { progress:RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }, outcome:self.outcome })))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
