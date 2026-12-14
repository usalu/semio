//! 📦️ Funded framing for simple, single-image lossless WebP containers.
//! See [RFC 9649 §2](https://www.rfc-editor.org/rfc/rfc9649.html#section-2).
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use std::mem::size_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContainerError { Cancelled, Truncated, RiffSignature, WebpSignature, RiffSize, UnsupportedChunk, ChunkSize, Padding }

/// 🧵️ Borrows the immutable source while reading a bounded, fixed-size RIFF header.
pub struct WebpLosslessCursor<'a> {
    source: &'a [u8], header: [u8;20], position: usize,
    outcome: Option<Result<(usize, usize), ContainerError>>,
}

/// 🧾️ Reports the paid mutation even when it establishes a framing error.
pub struct ContainerTurn { pub progress: RetainedCloneProgress, pub outcome: Option<Result<(usize, usize), ContainerError>> }

#[derive(Clone,Copy)]
pub(crate) struct ContainerState { header:[u8;20],position:usize,outcome:Option<Result<(usize,usize),ContainerError>> }
impl ContainerState {
    pub(crate) fn capture(cursor:&WebpLosslessCursor<'_>)->Self{Self{header:cursor.header,position:cursor.position,outcome:cursor.outcome}}
    pub(crate) fn bind(self,source:&[u8])->WebpLosslessCursor<'_>{WebpLosslessCursor{source,header:self.header,position:self.position,outcome:self.outcome}}
}
impl<'a> WebpLosslessCursor<'a> {
    /// 🎟️ Admits cursor custody without copying its source.
    pub fn admit(source: &'a [u8], cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, ContainerError>, ValueError> {
        if cancelled { return Ok(Err(ContainerError::Cancelled)); }
        let grant = effect.grant(); let bytes = size_of::<Self>();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        Ok(Ok(Some((Self { source, header:[0;20], position:0, outcome:None }, RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }))))
    }
    pub fn position(&self) -> usize { self.position }
    pub fn outcome(&self) -> Option<Result<(usize, usize), ContainerError>> { self.outcome }
    /// 🔗️ Returns the exact chunk payload only after all container bounds and padding are checked.
    pub fn payload(&self) -> Option<Result<&'a [u8], ContainerError>> {
        self.outcome.map(|result| result.map(|(start,end)| &self.source[start..end]))
    }
    fn finish(&self) -> Result<(usize, usize), ContainerError> {
        let h = &self.header;
        if &h[..4] != b"RIFF" { return Err(ContainerError::RiffSignature); }
        if &h[8..12] != b"WEBP" { return Err(ContainerError::WebpSignature); }
        let riff = u32::from_le_bytes(h[4..8].try_into().unwrap()) as u64;
        if riff + 8 != self.source.len() as u64 { return Err(ContainerError::RiffSize); }
        if &h[12..16] != b"VP8L" { return Err(ContainerError::UnsupportedChunk); }
        let len = u32::from_le_bytes(h[16..20].try_into().unwrap()) as u64;
        let end = 20 + len; let padded = end + (len & 1);
        if len < 5 || padded != self.source.len() as u64 { return Err(ContainerError::ChunkSize); }
        let end = usize::try_from(end).map_err(|_| ContainerError::ChunkSize)?;
        if len & 1 != 0 && self.source[end] != 0 { return Err(ContainerError::Padding); }
        Ok((20,end))
    }
    /// ▶️ Pays for one header-byte lookup and state transition; denied and cancelled turns are inert.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<ContainerTurn>, ContainerError>, ValueError> {
        if cancelled { return Ok(Err(ContainerError::Cancelled)); }
        if self.outcome.is_some() { return Ok(Ok(None)); }
        let grant = effect.grant(); let bytes = size_of::<Self>();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 4 || !effect.performed(4)? { return Ok(Ok(None)); }
        if let Some(byte) = self.source.get(self.position) {
            self.header[self.position] = *byte; self.position += 1;
            if self.position == self.header.len() { self.outcome = Some(self.finish()); }
        } else { self.outcome = Some(Err(ContainerError::Truncated)); }
        Ok(Ok(Some(ContainerTurn { progress:RetainedCloneProgress { copied_items:1, copied_bytes:bytes, ..Default::default() }, outcome:self.outcome })))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
