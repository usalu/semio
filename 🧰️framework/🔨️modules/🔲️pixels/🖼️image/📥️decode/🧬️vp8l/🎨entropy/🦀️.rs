//! 🎨 Funded literal-only VP8L entropy producer over five captured prefix tables.
//! See [RFC 9649 §3.7.2.3](https://www.rfc-editor.org/rfc/rfc9649.html#section-3.7.2.3).
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use std::mem::size_of;
use super::huffman::Vp8lHuffman;

#[path = "🔐️owned/🦀️.rs"]
pub mod owned;
pub use owned::OwnedVp8lLiteralCursor;
#[path = "🎨cache/🦀️.rs"]
pub mod cache;
#[path = "🧾️prefix/🦀️.rs"]
pub mod prefix;
#[path = "📏️backref/🦀️.rs"]
pub mod backref;
#[path = "🗃️output/🦀️.rs"]
pub mod output;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiteralError { Cancelled, Bounds, NotReady, Trees, Transforms, ColorCache, MetaGroups, BackReference, Truncated, InvalidCode }
/// 🪪️ The caller must derive these flags and all five trees from the same authenticated payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiteralFeatures { pub transforms: bool, pub cache_bits: u8, pub meta_groups: usize }
/// 🧾️ A completed pixel is transferred by value only once, with its paid mutation receipt.
pub struct LiteralTurn { pub progress: RetainedCloneProgress, pub pixel: Option<[u8;4]>, pub complete: bool, pub failure: Option<LiteralError> }
/// 🧵️ Borrows the exact immutable input and five completed entropy tables until the last pixel.
pub struct Vp8lLiteralCursor<'s, 't, 'a> {
    source: &'s [u8], trees: [&'t Vp8lHuffman<'a>;5], position: usize, end: usize,
    width: u32, total: usize, emitted: usize, channel: u8, code: u32, depth: usize, pixel: [u8;4],
    complete: bool, failure: Option<LiteralError>, backref_symbol: Option<u16>, cache_bits:u8, cache_slot:Option<usize>,
}
impl<'s, 't, 'a> Vp8lLiteralCursor<'s, 't, 'a> {
    /// 🎟️ Admits a caller-verified no-transform, single-group entropy stream.
    pub fn admit(source: &'s [u8], start: usize, end: usize, trees: [&'t Vp8lHuffman<'a>;5], width: u32, height: u32, maximum_pixels: usize, features: LiteralFeatures, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, LiteralError>, ValueError> {
        if cancelled { return Ok(Err(LiteralError::Cancelled)); }
        if features.transforms { return Ok(Err(LiteralError::Transforms)); }
        if features.cache_bits > 11 { return Ok(Err(LiteralError::ColorCache)); }
        if features.meta_groups != 1 { return Ok(Err(LiteralError::MetaGroups)); }
        let total = usize::try_from(u64::from(width) * u64::from(height)).ok();
        if width == 0 || height == 0 || width > 16384 || height > 16384 || total.is_none_or(|value| value > maximum_pixels) || start > end || end / 8 > source.len() || (end / 8 == source.len() && end % 8 != 0) { return Ok(Err(LiteralError::Bounds)); }
        let alphabets = [280 + if features.cache_bits == 0 {0} else {1usize << features.cache_bits},256,256,256,40];
        if trees.iter().zip(alphabets).enumerate().any(|(i,(tree,alphabet))| !tree.ready() || tree.alphabet_size() != alphabet || (i < 4 && tree.active_symbols() == 0)) { return Ok(Err(LiteralError::Trees)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        let cursor = Self { source, trees, position:start, end, width, total:total.unwrap(), emitted:0, channel:0, code:0, depth:0, pixel:[0;4], complete:false, failure:None, backref_symbol:None, cache_bits:features.cache_bits, cache_slot:None };
        Ok(Ok(Some((cursor, RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }))))
    }
    pub fn position_bits(&self) -> usize { self.position }
    pub fn complete(&self) -> bool { self.complete }
    pub fn failure(&self) -> Option<LiteralError> { self.failure }
    /// 🔗️ Names the consumed length symbol and source frontier for a separately funded backreference owner.
    pub fn backreference(&self) -> Option<(u16, usize, usize)> { self.backref_symbol.map(|symbol| (symbol, self.position, self.emitted)) }
    /// ▶️ Pays one source bit, singleton symbol, or pixel transfer before advancing state.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<LiteralTurn>, LiteralError>, ValueError> {
        if cancelled { return Ok(Err(LiteralError::Cancelled)); }
        if self.complete || self.failure.is_some() { return Ok(Ok(None)); }
        let bytes = size_of::<Self>() + 64; let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 4 || !effect.performed(4)? { return Ok(Ok(None)); }
        let mut state = owned::LiteralState::capture(self);
        let bit = if state.needs_bit(self.trees) { super::source_bit(self.source, state.position()) } else { None };
        let output = state.step(bit, self.trees); state.apply(self);
        Ok(Ok(Some(LiteralTurn { progress:RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }, pixel:output, complete:self.complete, failure:self.failure })))
    }
}

/// 🧵️ Decodes literal pixels directly from one immutable paged VP8L source.
pub struct PagedVp8lLiteralCursor<'s, 't, 'a, const N: usize> { source: &'s semio_framework_value::paged::PagedBytes<N>, trees: [&'t Vp8lHuffman<'a>; 5], state: owned::LiteralState }
impl<'s, 't, 'a, const N: usize> PagedVp8lLiteralCursor<'s, 't, 'a, N> {
    /// 🎟️ Binds verified tables and source without copying their owners.
    pub fn admit(source: &'s semio_framework_value::paged::PagedBytes<N>, start: usize, end: usize, trees: [&'t Vp8lHuffman<'a>; 5], width: u32, height: u32, maximum_pixels: usize, features: LiteralFeatures, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, LiteralError>, ValueError> {
        if cancelled { return Ok(Err(LiteralError::Cancelled)); }
        if features.transforms { return Ok(Err(LiteralError::Transforms)); }
        if features.cache_bits > 11 { return Ok(Err(LiteralError::ColorCache)); }
        if features.meta_groups != 1 { return Ok(Err(LiteralError::MetaGroups)); }
        let total = usize::try_from(u64::from(width) * u64::from(height)).ok();
        if width == 0 || height == 0 || width > 16384 || height > 16384 || total.is_none_or(|value| value > maximum_pixels) || start > end || source.len().checked_mul(8).is_none_or(|length| end > length) { return Ok(Err(LiteralError::Bounds)); }
        let alphabets = [280 + if features.cache_bits == 0 { 0 } else { 1usize << features.cache_bits }, 256, 256, 256, 40];
        if trees.iter().zip(alphabets).enumerate().any(|(i, (tree, alphabet))| !tree.ready() || tree.alphabet_size() != alphabet || (i < 4 && tree.active_symbols() == 0)) { return Ok(Err(LiteralError::Trees)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        let state = owned::LiteralState::initial(start, end, width, total.unwrap(), features.cache_bits);
        Ok(Ok(Some((Self { source, trees, state }, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))))
    }
    pub fn position_bits(&self) -> usize { self.state.position() }
    pub fn complete(&self) -> bool { self.state.complete() }
    pub fn failure(&self) -> Option<LiteralError> { self.state.failure() }
    /// 🔗️ Names a separately funded backreference without consuming it.
    pub fn backreference(&self) -> Option<(u16, usize, usize)> { self.state.backreference() }
    /// 📏️ Quotes the actual source path only when the next turn reads a bit.
    pub fn demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        if self.complete() || self.failure().is_some() { return Ok(Default::default()); }
        let depth = if self.state.needs_bit(self.trees) { self.source.byte_read_depth(self.state.position() / 8)?.max(1) } else { 1 };
        Ok(semio_framework_value::RetirementDemand { copy_bytes: size_of::<Self>() + 64, depth, ..Default::default() })
    }
    /// ▶️ Pays a page lookup, singleton symbol or pixel transition under the original grant.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<LiteralTurn>, LiteralError>, ValueError> {
        use semio_framework_value::ByteReadSource;
        if cancelled { return Ok(Err(LiteralError::Cancelled)); }
        if self.complete() || self.failure().is_some() { return Ok(Ok(None)); }
        let demand = self.demand()?; let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < demand.copy_bytes || grant.maximum_depth < demand.depth || effect.remaining_work_units()? < 4 || !effect.performed(4)? { return Ok(Ok(None)); }
        let bit = if self.state.needs_bit(self.trees) { let position = self.state.position(); let byte = self.source.byte_at(position / 8).ok_or_else(|| ValueError::invariant("paged VP8L literal source changed"))?; Some(((byte >> (position % 8)) & 1) != 0) } else { None };
        let pixel = self.state.step(bit, self.trees);
        Ok(Ok(Some(LiteralTurn { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }, pixel, complete: self.complete(), failure: self.failure() })))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
