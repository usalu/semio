//! 🧾️ One funded VP8L transform tag with its exact bit frontier.
//! See [RFC 9649 §3.5](https://www.rfc-editor.org/rfc/rfc9649.html#section-3.5).
use std::mem::size_of;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TransformTagError { Cancelled, Bounds, Truncated, Duplicate }

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
#[repr(u8)]
pub enum TransformKind { Predictor=0, Color=1, SubtractGreen=2, Index=3 }

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum TransformTag {
    End { next_bit:usize, seen:u8 },
    Transform { kind:TransformKind, next_bit:usize, seen:u8 },
}

pub struct TransformTagTurn {
    pub progress:RetainedCloneProgress,
    pub outcome:Option<Result<TransformTag,TransformTagError>>,
}

/// 🧵️ Borrows one exact immutable source until its single tag reaches a terminal frontier.
pub struct TransformTagCursor<'a> {
    source:&'a [u8], position:usize, end:usize, seen:u8, phase:u8, low:u8,
    outcome:Option<Result<TransformTag,TransformTagError>>,
}

#[derive(Clone,Copy)]
pub struct TransformTagState { position:usize,end:usize,seen:u8,phase:u8,low:u8,outcome:Option<Result<TransformTag,TransformTagError>> }
impl TransformTagState {
    pub fn capture(cursor:&TransformTagCursor<'_>)->Self{Self{position:cursor.position,end:cursor.end,seen:cursor.seen,phase:cursor.phase,low:cursor.low,outcome:cursor.outcome}}
    pub fn bind(self,source:&[u8])->TransformTagCursor<'_>{TransformTagCursor{source,position:self.position,end:self.end,seen:self.seen,phase:self.phase,low:self.low,outcome:self.outcome}}
}
impl TransformTagState {
    fn feed(&mut self, bit: Option<bool>) {
        let Some(bit) = bit else { self.outcome = Some(Err(TransformTagError::Truncated)); return };
        let bit = u8::from(bit); self.position += 1;
        match self.phase {
            0 if bit == 0 => self.outcome = Some(Ok(TransformTag::End { next_bit: self.position, seen: self.seen })),
            0 => self.phase = 1,
            1 => { self.low = bit; self.phase = 2; },
            _ => { let tag = self.low | (bit << 1); let mask = 1u8 << tag; self.outcome = Some(if self.seen & mask != 0 { Err(TransformTagError::Duplicate) } else { let kind = match tag { 0 => TransformKind::Predictor, 1 => TransformKind::Color, 2 => TransformKind::SubtractGreen, _ => TransformKind::Index }; Ok(TransformTag::Transform { kind, next_bit: self.position, seen: self.seen | mask }) }); },
        }
    }
}

impl<'a> TransformTagCursor<'a> {
    /// 🎟️ Admits a caller-authenticated bit range and already observed transform mask.
    pub fn admit(source:&'a [u8], start:usize, end:usize, seen:u8, cancelled:bool, effect:&mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self,RetainedCloneProgress)>,TransformTagError>,ValueError> {
        if cancelled { return Ok(Err(TransformTagError::Cancelled)); }
        if seen & !15 != 0 || start > end || source.len().checked_mul(8).is_none_or(|bits| end > bits) { return Ok(Err(TransformTagError::Bounds)); }
        let bytes=size_of::<Self>();let grant=effect.grant();
        if grant.maximum_items<1 || grant.maximum_copy_bytes<bytes || grant.maximum_depth<1 || effect.remaining_work_units()?<1 || !effect.performed(1)? { return Ok(Ok(None)); }
        Ok(Ok(Some((Self{source,position:start,end,seen,phase:0,low:0,outcome:None},RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()}))))
    }
    pub fn position_bits(&self)->usize { self.position }
    pub fn outcome(&self)->Option<Result<TransformTag,TransformTagError>> { self.outcome }

    /// ▶️ Pays one source-bit observation and transition; denied and canceled turns are inert.
    pub fn advance(&mut self,cancelled:bool,effect:&mut RetainedAllocationEffect<'_>)->Result<Result<Option<TransformTagTurn>,TransformTagError>,ValueError>{
        if cancelled { return Ok(Err(TransformTagError::Cancelled)); }
        if self.outcome.is_some() { return Ok(Ok(None)); }
        let bytes=size_of::<Self>();let grant=effect.grant();
        if grant.maximum_items<1 || grant.maximum_copy_bytes<bytes || grant.maximum_depth<1 || effect.remaining_work_units()?<2 || !effect.performed(2)? { return Ok(Ok(None)); }
        let bit = if self.position == self.end { None } else { super::source_bit(self.source, self.position) };
        let mut state = TransformTagState::capture(self); state.feed(bit); *self = state.bind(self.source);
        Ok(Ok(Some(TransformTagTurn{progress:RetainedCloneProgress{copied_items:1,copied_bytes:bytes,..Default::default()},outcome:self.outcome})))
    }
}

/// 🧵️ Parses the shared transform tag directly from the exact paged source.
pub struct PagedTransformTagCursor<'a, const N: usize> { source: &'a semio_framework_value::paged::PagedBytes<N>, state: TransformTagState }
impl TransformTagState {
    pub(crate) fn capture_paged<const N: usize>(c: &PagedTransformTagCursor<'_, N>) -> Self { c.state }
    pub(crate) fn bind_paged<const N: usize>(self, source: &semio_framework_value::paged::PagedBytes<N>) -> PagedTransformTagCursor<'_, N> { PagedTransformTagCursor { source, state: self } }
}
impl<'a, const N: usize> PagedTransformTagCursor<'a, N> {
    /// 🎟️ Binds a valid source extent without copying its pages.
    pub fn admit(source: &'a semio_framework_value::paged::PagedBytes<N>, start: usize, end: usize, seen: u8, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, TransformTagError>, ValueError> {
        if cancelled { return Ok(Err(TransformTagError::Cancelled)); }
        if seen & !15 != 0 || start > end || source.len().checked_mul(8).is_none_or(|length| end > length) { return Ok(Err(TransformTagError::Bounds)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        let state = TransformTagState { position: start, end, seen, phase: 0, low: 0, outcome: None };
        Ok(Ok(Some((Self { source, state }, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))))
    }
    pub fn position_bits(&self) -> usize { self.state.position }
    pub fn outcome(&self) -> Option<Result<TransformTag, TransformTagError>> { self.state.outcome }
    /// 📏️ Quotes the structural page path and parser state for the next turn.
    pub fn demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        if self.state.outcome.is_some() { return Ok(Default::default()); }
        let depth = if self.state.position < self.state.end { self.source.byte_read_depth(self.state.position / 8)?.max(1) } else { 1 };
        Ok(semio_framework_value::RetirementDemand { copy_bytes: size_of::<Self>(), depth, ..Default::default() })
    }
    /// ⛽️ Quotes the original page traversal and one bounded state transition.
    pub fn work_demand(&self) -> u64 { if !(self.state.outcome.is_none() && self.state.position < self.state.end) { return 1; } self.source.retained_bytes().get_source_work_demand(self.state.position / 8).unwrap_or(u64::MAX).saturating_add(1) }
    /// ▶️ Pays one page lookup before applying the shared transform transition.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<TransformTagTurn>, TransformTagError>, ValueError> {
        use semio_framework_value::ByteReadSource;
        if cancelled { return Ok(Err(TransformTagError::Cancelled)); }
        if self.state.outcome.is_some() { return Ok(Ok(None)); }
        let demand = self.demand()?; let grant = effect.grant();
        let work = self.work_demand();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < work || !effect.performed(work)? { return Ok(Ok(None)); }
        let bit = if self.state.position == self.state.end { None } else {
            let byte = self.source.byte_at(self.state.position / 8).ok_or_else(|| ValueError::invariant("paged VP8L transform source changed"))?;
            Some(((byte >> (self.state.position % 8)) & 1) != 0)
        };
        self.state.feed(bit);
        Ok(Ok(Some(TransformTagTurn { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }, outcome: self.state.outcome })))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
