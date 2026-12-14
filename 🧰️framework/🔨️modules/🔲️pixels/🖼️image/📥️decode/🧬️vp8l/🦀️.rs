//! 🖼️ Funded, immutable-source VP8L header and least-significant-bit cursor.
//! See [RFC 9649 §3](https://www.rfc-editor.org/rfc/rfc9649.html#section-3).

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use std::mem::size_of;

#[path = "🎞️job/🦀️.rs"]
pub mod job;
#[path = "📦️container/🦀️.rs"]
pub mod container;
#[path = "🎼️huffman/🦀️.rs"]
pub mod huffman;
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

fn source_bit(payload: &[u8], position: usize) -> Option<bool> {
    payload.get(position / 8).map(|value| ((value >> (position % 8)) & 1) != 0)
}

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
pub(crate) struct HeaderState { bits:u8,raw:u64,maximum_pixels:u64,outcome:Option<Result<Vp8lHeader,Vp8lHeaderError>> }
impl HeaderState {
    pub(crate) fn capture(cursor:&Vp8lHeaderCursor<'_>)->Self{Self{bits:cursor.bits,raw:cursor.raw,maximum_pixels:cursor.maximum_pixels,outcome:cursor.outcome}}
    pub(crate) fn bind(self,payload:&[u8])->Vp8lHeaderCursor<'_>{Vp8lHeaderCursor{payload,bits:self.bits,raw:self.raw,maximum_pixels:self.maximum_pixels,outcome:self.outcome}}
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
        let at = usize::from(self.bits);
        let bit = source_bit(self.payload, at).expect("admitted VP8L header extent");
        self.raw |= u64::from(bit) << at;
        self.bits += 1;
        if self.bits == 8 && self.raw != 0x2f { self.outcome = Some(Err(Vp8lHeaderError::Signature)); }
        if self.bits == 40 {
            let packed = self.raw >> 8;
            let width = ((packed & 0x3fff) + 1) as u32;
            let height = (((packed >> 14) & 0x3fff) + 1) as u32;
            self.outcome = Some(if packed >> 29 != 0 { Err(Vp8lHeaderError::Version) }
                else if u64::from(width) * u64::from(height) > self.maximum_pixels { Err(Vp8lHeaderError::PixelLimit) }
                else { Ok(Vp8lHeader { width, height, alpha_hint: ((packed >> 28) & 1) != 0 }) });
        }
        let progress = RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<Self>(), ..Default::default() };
        Ok(Ok(Some(Vp8lHeaderTurn { progress, outcome: self.outcome })))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
