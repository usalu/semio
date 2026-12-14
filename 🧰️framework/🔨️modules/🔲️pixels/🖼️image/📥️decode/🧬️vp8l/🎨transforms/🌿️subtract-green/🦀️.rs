//! 🌿️ Funded one-pixel inverse VP8L subtract-green transform.
//! See [RFC 9649 §3.5.3](https://www.rfc-editor.org/rfc/rfc9649.html#section-3.5.3).
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use std::mem::size_of;

pub(super) fn inverse(pixel: &mut [u8;4]) { pixel[0] = pixel[0].wrapping_add(pixel[1]); pixel[2] = pixel[2].wrapping_add(pixel[1]); }

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SubtractGreenError { Cancelled, Missing, NotReady, DestinationOccupied }
/// 🔐️ Owns one pixel until its inverse transform and paid transfer are complete.
pub struct SubtractGreenCursor { pixel: Option<[u8;4]>, done: bool }
impl SubtractGreenCursor {
    /// 🎟️ Moves the caller's pixel only after its complete admission is funded.
    pub fn admit(input:&mut Option<[u8;4]>, cancelled:bool, effect:&mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self,RetainedCloneProgress)>,SubtractGreenError>,ValueError> {
        if cancelled { return Ok(Err(SubtractGreenError::Cancelled)); }
        if input.is_none() { return Ok(Err(SubtractGreenError::Missing)); }
        let bytes=size_of::<Self>()+size_of::<Option<[u8;4]>>(); let grant=effect.grant();
        if grant.maximum_items < 2 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        let cursor=Self { pixel:input.take(), done:false };
        Ok(Ok(Some((cursor,RetainedCloneProgress { copied_items:2, copied_bytes:bytes, ..Default::default() }))))
    }
    pub fn ready(&self) -> bool { self.done && self.pixel.is_some() }
    /// ▶️ Pays the fixed channel update before mutating the owned pixel.
    pub fn advance(&mut self, cancelled:bool, effect:&mut RetainedAllocationEffect<'_>) -> Result<Result<Option<RetainedCloneProgress>,SubtractGreenError>,ValueError> {
        if cancelled { return Ok(Err(SubtractGreenError::Cancelled)); }
        if self.done { return Ok(Ok(None)); }
        if self.pixel.is_none() { return Ok(Err(SubtractGreenError::Missing)); }
        let bytes=size_of::<Self>(); let grant=effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 4 || !effect.performed(4)? { return Ok(Ok(None)); }
        inverse(self.pixel.as_mut().unwrap()); self.done=true;
        Ok(Ok(Some(RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() })))
    }
    /// 📤️ Transfers exactly one completed pixel into an empty caller-owned slot.
    pub fn take(&mut self, destination:&mut Option<[u8;4]>, cancelled:bool, effect:&mut RetainedAllocationEffect<'_>) -> Result<Result<Option<RetainedCloneProgress>,SubtractGreenError>,ValueError> {
        if cancelled { return Ok(Err(SubtractGreenError::Cancelled)); }
        if destination.is_some() { return Ok(Err(SubtractGreenError::DestinationOccupied)); }
        if !self.done { return Ok(Err(SubtractGreenError::NotReady)); }
        if self.pixel.is_none() { return Ok(Err(SubtractGreenError::Missing)); }
        let bytes=2*size_of::<Option<[u8;4]>>(); let grant=effect.grant();
        if grant.maximum_items < 2 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        *destination=self.pixel.take();
        Ok(Ok(Some(RetainedCloneProgress { copied_items:2, copied_bytes:bytes, ..Default::default() })))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
