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
    fn accept_symbol(&mut self, symbol: u16) {
        self.code = 0; self.depth = 0;
        if self.channel == 0 && symbol >= 280 { self.cache_slot = Some(usize::from(symbol - 280)); self.failure = Some(LiteralError::ColorCache); return; }
        if self.channel == 0 && symbol >= 256 { self.backref_symbol = Some(symbol); self.failure = Some(LiteralError::BackReference); return; }
        let index = [1usize,0,2,3][usize::from(self.channel)];
        self.pixel[index] = symbol as u8; self.channel += 1;
    }
    /// ▶️ Pays one source bit, singleton symbol, or pixel transfer before advancing state.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<LiteralTurn>, LiteralError>, ValueError> {
        if cancelled { return Ok(Err(LiteralError::Cancelled)); }
        if self.complete || self.failure.is_some() { return Ok(Ok(None)); }
        let bytes = size_of::<Self>() + 64; let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 4 || !effect.performed(4)? { return Ok(Ok(None)); }
        let mut output = None;
        if self.channel == 4 {
            output = Some(self.pixel); self.emitted += 1; self.channel = 0; self.pixel = [0;4];
            if self.emitted == self.total { self.complete = true; }
        } else {
            let tree = self.trees[usize::from(self.channel)];
            if let Some(symbol) = tree.single_symbol() { self.accept_symbol(symbol); }
            else if self.position == self.end { self.failure = Some(LiteralError::Truncated); }
            else {
                let bit = super::source_bit(self.source, self.position).expect("admitted entropy source");
                self.position += 1; self.code = (self.code << 1) | u32::from(bit); self.depth += 1;
                if let Some(symbol) = tree.prefix_symbol(self.code, self.depth) { self.accept_symbol(symbol); }
                else if self.depth == 15 { self.failure = Some(LiteralError::InvalidCode); }
            }
        }
        Ok(Ok(Some(LiteralTurn { progress:RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }, pixel:output, complete:self.complete, failure:self.failure })))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
