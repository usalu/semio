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
impl NormalPreludeState{pub(crate) fn position_bits(&self)->usize{self.position}pub(crate) fn capture(c:&NormalPreludeCursor<'_>)->Self{Self{position:c.position,end:c.end,alphabet:c.alphabet,phase:c.phase,width:c.width,used:c.used,value:c.value,count:c.count,index:c.index,lengths:c.lengths,outcome:c.outcome}}pub(crate) fn bind(self,source:&[u8])->NormalPreludeCursor<'_>{NormalPreludeCursor{source,position:self.position,end:self.end,alphabet:self.alphabet,phase:self.phase,width:self.width,used:self.used,value:self.value,count:self.count,index:self.index,lengths:self.lengths,outcome:self.outcome}}}
impl NormalPreludeState {
    fn feed(&mut self, bit: Option<bool>) {
        let Some(bit) = bit else { self.outcome = Some(Err(NormalPreludeError::Truncated)); return };
        self.position += 1;
        if self.phase == 2 {
            if bit { self.phase = 3; self.width = 3; } else { self.outcome = Some(Ok(NormalPrelude { max_symbol: self.alphabet, end_bit: self.position })); }
        } else {
            self.value |= u32::from(bit) << self.used; self.used += 1;
            if self.used == self.width {
                match self.phase {
                    0 => { self.count = 4 + self.value as u8; self.phase = 1; self.width = 3; },
                    1 => { self.lengths[ORDER[usize::from(self.index)]] = self.value as u8; self.index += 1; if self.index == self.count { self.phase = 2; self.width = 1; } },
                    3 => { self.width = 2 + 2 * self.value as u8; self.phase = 4; },
                    4 => { let count = self.value + 2; self.outcome = Some(if count > u32::from(self.alphabet) { Err(NormalPreludeError::SymbolLimit) } else { Ok(NormalPrelude { max_symbol: count as u16, end_bit: self.position }) }); },
                    _ => unreachable!(),
                }
                self.used = 0; self.value = 0;
            }
        }
    }
}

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
        let bit = if self.position == self.end { None } else { super::super::source_bit(self.source, self.position) };
        let mut state = NormalPreludeState::capture(self); state.feed(bit); *self = state.bind(self.source);
        Ok(Ok(Some(NormalPreludeTurn { progress:RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }, outcome:self.outcome })))
    }
}

/// 🧵️ Parses the shared normal-code prelude from the exact paged source.
pub struct PagedNormalPreludeCursor<'a, const N: usize> { source: &'a semio_framework_value::paged::PagedBytes<N>, state: NormalPreludeState }
impl<'a, const N: usize> PagedNormalPreludeCursor<'a, N> {
    /// 🎟️ Binds a valid source extent without copying its pages.
    pub fn admit(source: &'a semio_framework_value::paged::PagedBytes<N>, start: usize, end: usize, alphabet: u16, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, NormalPreludeError>, ValueError> {
        if cancelled { return Ok(Err(NormalPreludeError::Cancelled)); }
        if alphabet == 0 || usize::from(alphabet) > super::VP8L_MAX_SYMBOLS || start > end || source.len().checked_mul(8).is_none_or(|length| end > length) { return Ok(Err(NormalPreludeError::Bounds)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < bytes as u64 || !effect.performed(bytes as u64)? { return Ok(Ok(None)); }
        let state = NormalPreludeState { position: start, end, alphabet, phase: 0, width: 4, used: 0, value: 0, count: 0, index: 0, lengths: [0; 19], outcome: None };
        Ok(Ok(Some((Self { source, state }, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))))
    }
    pub fn position_bits(&self) -> usize { self.state.position }
    pub fn outcome(&self) -> Option<Result<NormalPrelude, NormalPreludeError>> { self.state.outcome }
    pub(crate) fn snapshot(&self) -> NormalPreludeState { self.state }
    pub(crate) fn restore(source: &'a semio_framework_value::paged::PagedBytes<N>, state: NormalPreludeState) -> Self { Self { source, state } }
    /// 🌳️ Borrows the completed, bounded meta-code roster.
    pub fn meta_lengths(&self) -> Option<&[u8; 19]> { if matches!(self.state.outcome, Some(Ok(_))) { Some(&self.state.lengths) } else { None } }
    /// 📏️ Quotes the structural page path and parser state for the next turn.
    pub fn demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        if self.state.outcome.is_some() { return Ok(Default::default()); }
        let depth = if self.state.position < self.state.end { self.source.byte_read_depth(self.state.position / 8)?.max(1) } else { 1 };
        Ok(semio_framework_value::RetirementDemand { copy_bytes: size_of::<Self>(), depth, ..Default::default() })
    }
    /// ⛽️ Quotes the next parser transition and original page lookup.
    pub fn work_demand(&self) -> Result<u64, ValueError> {
        if self.state.outcome.is_some() { return Ok(0); }
        if self.state.position == self.state.end { return Ok(1); }
        self.source.retained_bytes().get_source_work_demand(self.state.position / 8)?.checked_add(1).ok_or_else(|| ValueError::invariant("paged VP8L parser work overflow"))
    }
    /// ▶️ Pays one page lookup before applying the shared normal-code transition.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<NormalPreludeTurn>, NormalPreludeError>, ValueError> {
        use semio_framework_value::ByteReadSource;
        if cancelled { return Ok(Err(NormalPreludeError::Cancelled)); }
        if self.state.outcome.is_some() { return Ok(Ok(None)); }
        let demand = self.demand()?; let work = self.work_demand()?; let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < work || !effect.performed(work)? { return Ok(Ok(None)); }
        let bit = if self.state.position == self.state.end { None } else {
            let byte = self.source.byte_at(self.state.position / 8).ok_or_else(|| ValueError::invariant("paged VP8L normal-code source changed"))?;
            Some(((byte >> (self.state.position % 8)) & 1) != 0)
        };
        self.state.feed(bit);
        Ok(Ok(Some(NormalPreludeTurn { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }, outcome: self.state.outcome })))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
