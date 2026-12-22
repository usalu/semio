//! 🖼️ Funded, immutable-source VP8L header and least-significant-bit cursor.
//! See [RFC 9649 §3](https://www.rfc-editor.org/rfc/rfc9649.html#section-3).

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
#[path = "🎞️job/📦️paged-prelude.rs"]
pub mod paged_prelude;

#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum WebpPreludeError { Cancelled, MissingSource, Container(container::ContainerError), Header(Vp8lHeaderError), Transform(transform_tag::TransformTagError), Entropy(entropy::prefix::EntropyPrefixError), UnsupportedTransform, MetaGroups, BitLimit }
use std::mem::size_of;

pub use semio_framework_pixels_vp8l_huffman::retire_one;
#[path = "📦️container/🦀️.rs"]
pub mod container;
pub use semio_framework_pixels_vp8l_huffman::huffman;
#[path = "🎨transforms/🧾️tag/🦀️.rs"]
pub mod transform_tag;
#[path = "🎨entropy/🦀️.rs"]
pub mod entropy;
#[path = "🎨transforms/🌿️subtract-green/🦀️.rs"]
pub mod subtract_green;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vp8lHeaderError { Cancelled, Truncated, Signature, Version, PixelLimit, BitLimit }

/// 📏️ The alpha bit is a hint, not a guarantee of opaque or transparent output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vp8lHeader { pub width: u32, pub height: u32, pub alpha_hint: bool }

use semio_framework_pixels_vp8l_huffman::source_bit;

/// 🔬️ Incrementally borrows least-significant-first bits from an immutable payload.
pub struct Vp8lBitCursor<'a> { payload: &'a [u8], position: usize }

impl<'a> Vp8lBitCursor<'a> {
    /// 🎟️ Admits fixed cursor custody without copying its input.
    pub fn admit(payload: &'a [u8], cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, Vp8lHeaderError>, ValueError> {
        if cancelled { return Ok(Err(Vp8lHeaderError::Cancelled)); }
        let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < size_of::<Self>() || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        Ok(Ok(Some((Self { payload, position: 0 }, RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Self>(), ..Default::default() }))))
    }
    pub fn position_bits(&self) -> usize { self.position }
    /// ▶️ Pays one bounded bit lookup and state update; None bit marks end of payload.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Option<bool>, RetainedCloneProgress)>, Vp8lHeaderError>, ValueError> {
        if cancelled { return Ok(Err(Vp8lHeaderError::Cancelled)); }
        if self.position == usize::MAX { return Ok(Err(Vp8lHeaderError::BitLimit)); }
        let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < size_of::<Self>() || grant.maximum_depth < 1 || effect.remaining_work_units()? < 2 || !effect.performed(2)? { return Ok(Ok(None)); }
        let bit = source_bit(self.payload, self.position);
        if bit.is_some() { self.position += 1; }
        Ok(Ok(Some((bit, RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Self>(), ..Default::default() }))))
    }
}

/// 🧵️ Keeps an exact paged source borrowed while reading bounded least-significant-first bits.
pub struct PagedVp8lBitCursor<'a, const N: usize> { source: &'a semio_framework_value::paged::PagedBytes<N>, position: usize, end: usize }
impl<'a, const N: usize> PagedVp8lBitCursor<'a, N> {
    /// 🎟️ Binds only a valid source extent and leaves the source untouched on refusal.
    pub fn admit(source: &'a semio_framework_value::paged::PagedBytes<N>, start: usize, end: usize, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, Vp8lHeaderError>, ValueError> {
        if cancelled { return Ok(Err(Vp8lHeaderError::Cancelled)); }
        if start > end || source.len().checked_mul(8).is_none_or(|length| end > length) { return Ok(Err(Vp8lHeaderError::BitLimit)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        Ok(Ok(Some((Self { source, position: start, end }, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))))
    }
    pub fn position_bits(&self) -> usize { self.position }
    /// 📏️ Quotes the original page path and cursor state for the next bit.
    pub fn demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        let depth = if self.position < self.end { self.source.byte_read_depth(self.position / 8)?.max(1) } else { 1 };
        Ok(semio_framework_value::RetirementDemand { copy_bytes: size_of::<Self>(), depth, ..Default::default() })
    }
    /// ⛽️ Quotes the original page traversal and one bounded state transition.
    pub fn work_demand(&self) -> u64 { if !(self.position < self.end) { return 1; } self.source.retained_bytes().get_source_work_demand(self.position / 8).unwrap_or(u64::MAX).saturating_add(1) }
    /// ▶️ Pays the source page path before borrowing one bit or observing the end.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Option<bool>, RetainedCloneProgress)>, Vp8lHeaderError>, ValueError> {
        use semio_framework_value::ByteReadSource;
        if cancelled { return Ok(Err(Vp8lHeaderError::Cancelled)); }
        let demand = self.demand()?; let grant = effect.grant();
        let work = self.work_demand();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < work || !effect.performed(work)? { return Ok(Ok(None)); }
        let bit = if self.position == self.end { None } else {
            let byte = self.source.byte_at(self.position / 8).ok_or_else(|| ValueError::invariant("paged VP8L source extent changed"))?;
            let bit = ((byte >> (self.position % 8)) & 1) != 0; self.position += 1; Some(bit)
        };
        Ok(Ok(Some((bit, RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))))
    }
}

/// 🧵️ Borrows the exact immutable payload for its entire life and tracks its bit frontier.
pub struct Vp8lHeaderCursor<'a> {
    payload: &'a [u8],
    bits: u8,
    raw: u64,
    maximum_pixels: u64,
    outcome: Option<Result<Vp8lHeader, Vp8lHeaderError>>,
}

/// 🧾️ Includes the physical mutation receipt even when the admitted bit detects an error.
pub struct Vp8lHeaderTurn {
    pub progress: RetainedCloneProgress,
    pub outcome: Option<Result<Vp8lHeader, Vp8lHeaderError>>,
}

#[derive(Clone,Copy)]
pub struct HeaderState { bits:u8,raw:u64,maximum_pixels:u64,outcome:Option<Result<Vp8lHeader,Vp8lHeaderError>> }
impl HeaderState {
    pub fn capture(cursor:&Vp8lHeaderCursor<'_>)->Self{Self{bits:cursor.bits,raw:cursor.raw,maximum_pixels:cursor.maximum_pixels,outcome:cursor.outcome}}
    pub fn bind(self,payload:&[u8])->Vp8lHeaderCursor<'_>{Vp8lHeaderCursor{payload,bits:self.bits,raw:self.raw,maximum_pixels:self.maximum_pixels,outcome:self.outcome}}
}
impl HeaderState {
    fn feed(&mut self, bit: bool) {
        let at = usize::from(self.bits); self.raw |= u64::from(bit) << at; self.bits += 1;
        if self.bits == 8 && self.raw != 0x2f { self.outcome = Some(Err(Vp8lHeaderError::Signature)); }
        if self.bits == 40 {
            let packed = self.raw >> 8; let width = ((packed & 0x3fff) + 1) as u32; let height = (((packed >> 14) & 0x3fff) + 1) as u32;
            self.outcome = Some(if packed >> 29 != 0 { Err(Vp8lHeaderError::Version) } else if u64::from(width) * u64::from(height) > self.maximum_pixels { Err(Vp8lHeaderError::PixelLimit) } else { Ok(Vp8lHeader { width, height, alpha_hint: ((packed >> 28) & 1) != 0 }) });
        }
    }
}

impl<'a> Vp8lHeaderCursor<'a> {
    /// 🌱️ Admits a cursor without copying its source; refusal preserves source ownership.
    pub fn admit(payload: &'a [u8], maximum_pixels: u64, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, Vp8lHeaderError>, ValueError> {
        if cancelled { return Ok(Err(Vp8lHeaderError::Cancelled)); }
        if payload.len() < 5 { return Ok(Err(Vp8lHeaderError::Truncated)); }
        if maximum_pixels == 0 { return Ok(Err(Vp8lHeaderError::PixelLimit)); }
        let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < size_of::<Self>() || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Self>(), ..Default::default() };
        Ok(Ok(Some((Self { payload, bits: 0, raw: 0, maximum_pixels, outcome: None }, progress))))
    }

    pub fn position_bits(&self) -> u8 { self.bits }
    pub fn outcome(&self) -> Option<Result<Vp8lHeader, Vp8lHeaderError>> { self.outcome }

    /// ▶️ Pays one source-bit lookup and one state transition; denied and cancelled turns are inert.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<Vp8lHeaderTurn>, Vp8lHeaderError>, ValueError> {
        if cancelled { return Ok(Err(Vp8lHeaderError::Cancelled)); }
        if self.outcome.is_some() { return Ok(Ok(None)); }
        let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < size_of::<Self>() || grant.maximum_depth < 1 || effect.remaining_work_units()? < 2 || !effect.performed(2)? { return Ok(Ok(None)); }
        let bit = source_bit(self.payload, usize::from(self.bits)).expect("admitted VP8L header extent");
        let mut state = HeaderState::capture(self); state.feed(bit); *self = state.bind(self.payload);
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Self>(), ..Default::default() };
        Ok(Ok(Some(Vp8lHeaderTurn { progress, outcome: self.outcome })))
    }
}

/// 🧵️ Reads the shared VP8L header state directly from an immutable paged source.
pub struct PagedVp8lHeaderCursor<'a, const N: usize> { source: &'a semio_framework_value::paged::PagedBytes<N>, start: usize, state: HeaderState }
#[derive(Clone, Copy)]
pub(crate) struct PagedHeaderState { start: usize, state: HeaderState }
impl PagedHeaderState {
    pub(crate) fn capture<const N: usize>(c: &PagedVp8lHeaderCursor<'_, N>) -> Self { Self { start: c.start, state: c.state } }
    pub(crate) fn bind<const N: usize>(self, source: &semio_framework_value::paged::PagedBytes<N>) -> PagedVp8lHeaderCursor<'_, N> { PagedVp8lHeaderCursor { source, start: self.start, state: self.state } }
}
impl<'a, const N: usize> PagedVp8lHeaderCursor<'a, N> {
    /// 🎟️ Binds the exact five-byte source extent without copying its pages.
    pub fn admit(source: &'a semio_framework_value::paged::PagedBytes<N>, start: usize, maximum_pixels: u64, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, Vp8lHeaderError>, ValueError> {
        if cancelled { return Ok(Err(Vp8lHeaderError::Cancelled)); }
        if start.checked_add(5).is_none_or(|end| end > source.len()) { return Ok(Err(Vp8lHeaderError::Truncated)); }
        if maximum_pixels == 0 { return Ok(Err(Vp8lHeaderError::PixelLimit)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        let state = HeaderState { bits: 0, raw: 0, maximum_pixels, outcome: None };
        Ok(Ok(Some((Self { source, start, state }, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))))
    }
    pub fn position_bits(&self) -> u8 { self.state.bits }
    pub fn outcome(&self) -> Option<Result<Vp8lHeader, Vp8lHeaderError>> { self.state.outcome }
    /// 📏️ Quotes the original page path and header state for the next bit.
    pub fn demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        if self.state.outcome.is_some() { return Ok(Default::default()); }
        let index = self.start + usize::from(self.state.bits) / 8;
        Ok(semio_framework_value::RetirementDemand { copy_bytes: size_of::<Self>(), depth: self.source.byte_read_depth(index)?.max(1), ..Default::default() })
    }
    /// ⛽️ Quotes the original page traversal and one bounded state transition.
    pub fn work_demand(&self) -> u64 { if !(self.state.outcome.is_none()) { return 1; } self.source.retained_bytes().get_source_work_demand(self.start + usize::from(self.state.bits) / 8).unwrap_or(u64::MAX).saturating_add(1) }
    /// ▶️ Pays one page lookup before applying the shared header transition.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<Vp8lHeaderTurn>, Vp8lHeaderError>, ValueError> {
        use semio_framework_value::ByteReadSource;
        if cancelled { return Ok(Err(Vp8lHeaderError::Cancelled)); }
        if self.state.outcome.is_some() { return Ok(Ok(None)); }
        let demand = self.demand()?; let grant = effect.grant();
        let work = self.work_demand();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < work || !effect.performed(work)? { return Ok(Ok(None)); }
        let index = self.start + usize::from(self.state.bits) / 8;
        let byte = self.source.byte_at(index).ok_or_else(|| ValueError::invariant("paged VP8L header source changed"))?;
        self.state.feed(((byte >> (self.state.bits % 8)) & 1) != 0);
        Ok(Ok(Some(Vp8lHeaderTurn { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }, outcome: self.state.outcome })))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;

#[cfg(test)]
#[path = "🧪️huffman-flow.rs"]
mod huffman_flow_tests;
