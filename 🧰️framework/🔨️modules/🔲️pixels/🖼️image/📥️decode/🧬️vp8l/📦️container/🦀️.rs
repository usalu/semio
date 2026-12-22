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
pub struct ContainerState { header:[u8;20],position:usize,outcome:Option<Result<(usize,usize),ContainerError>> }
impl ContainerState {
    pub fn capture(cursor:&WebpLosslessCursor<'_>)->Self{Self{header:cursor.header,position:cursor.position,outcome:cursor.outcome}}
    pub fn bind(self,source:&[u8])->WebpLosslessCursor<'_>{WebpLosslessCursor{source,header:self.header,position:self.position,outcome:self.outcome}}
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

/// 🧵️ Borrows the exact paged RIFF owner and reads one funded source byte per turn.
pub struct PagedWebpLosslessCursor<'a, const N: usize> {
    source: &'a semio_framework_value::paged::PagedBytes<N>,
    header: [u8; 20],
    position: usize,
    padding: Option<(usize, usize)>,
    outcome: Option<Result<(usize, usize), ContainerError>>,
}

#[derive(Clone, Copy)]
pub(crate) struct PagedContainerState { header: [u8; 20], position: usize, padding: Option<(usize, usize)>, outcome: Option<Result<(usize, usize), ContainerError>> }
impl PagedContainerState {
    pub(crate) fn capture<const N: usize>(c: &PagedWebpLosslessCursor<'_, N>) -> Self { Self { header: c.header, position: c.position, padding: c.padding, outcome: c.outcome } }
    pub(crate) fn bind<const N: usize>(self, source: &semio_framework_value::paged::PagedBytes<N>) -> PagedWebpLosslessCursor<'_, N> { PagedWebpLosslessCursor { source, header: self.header, position: self.position, padding: self.padding, outcome: self.outcome } }
}
impl<'a, const N: usize> PagedWebpLosslessCursor<'a, N> {
    /// 🎟️ Binds the original source without moving or copying its pages.
    pub fn admit(source: &'a semio_framework_value::paged::PagedBytes<N>, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, ContainerError>, ValueError> {
        if cancelled { return Ok(Err(ContainerError::Cancelled)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        Ok(Ok(Some((Self { source, header: [0; 20], position: 0, padding: None, outcome: None }, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))))
    }
    pub fn position(&self) -> usize { self.position }
    pub fn outcome(&self) -> Option<Result<(usize, usize), ContainerError>> { self.outcome }
    /// 📏️ Quotes the next original source lookup without touching its contents.
    pub fn demand(&self) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        if self.outcome.is_some() { return Ok(Default::default()); }
        let index = self.padding.map_or(self.position, |(_, end)| end);
        let depth = if index < self.source.len() { self.source.byte_read_depth(index)?.max(1) } else { 1 };
        Ok(semio_framework_value::RetirementDemand { copy_bytes: size_of::<Self>(), depth, ..Default::default() })
    }
    /// ⛽️ Returns the bounded work required by the next source read.
    pub fn work_demand(&self) -> u64 { if self.outcome.is_some() { return 0; } let index = self.padding.map_or(self.position, |(_, end)| end); if index >= self.source.len() { return 1; } self.source.retained_bytes().get_source_work_demand(index).unwrap_or(u64::MAX).saturating_add(1) }
    fn bounds(&self) -> Result<(usize, usize, bool), ContainerError> {
        let h = &self.header;
        if &h[..4] != b"RIFF" { return Err(ContainerError::RiffSignature); }
        if &h[8..12] != b"WEBP" { return Err(ContainerError::WebpSignature); }
        let riff = u32::from_le_bytes(h[4..8].try_into().unwrap()) as u64;
        if riff + 8 != self.source.len() as u64 { return Err(ContainerError::RiffSize); }
        if &h[12..16] != b"VP8L" { return Err(ContainerError::UnsupportedChunk); }
        let length = u32::from_le_bytes(h[16..20].try_into().unwrap()) as u64;
        let end = 20 + length;
        if length < 5 || end + (length & 1) != self.source.len() as u64 { return Err(ContainerError::ChunkSize); }
        Ok((20, usize::try_from(end).map_err(|_| ContainerError::ChunkSize)?, length & 1 != 0))
    }
    /// ▶️ Pays the actual paged lookup depth before reading a header or padding byte.
    pub fn advance(&mut self, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<ContainerTurn>, ContainerError>, ValueError> {
        use semio_framework_value::ByteReadSource;
        if cancelled { return Ok(Err(ContainerError::Cancelled)); }
        if self.outcome.is_some() { return Ok(Ok(None)); }
        let index = self.padding.map_or(self.position, |(_, end)| end);
        let demand = self.demand()?;
        let bytes = demand.copy_bytes; let depth = demand.depth; let grant = effect.grant();
        let work = self.work_demand();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < depth || effect.remaining_work_units()? < work || !effect.performed(work)? { return Ok(Ok(None)); }
        if let Some((start, end)) = self.padding.take() {
            self.outcome = Some(if self.source.byte_at(index) == Some(0) { Ok((start, end)) } else { Err(ContainerError::Padding) });
        } else if let Some(byte) = self.source.byte_at(index) {
            self.header[self.position] = byte; self.position += 1;
            if self.position == self.header.len() {
                match self.bounds() {
                    Ok((start, end, true)) => self.padding = Some((start, end)),
                    Ok((start, end, false)) => self.outcome = Some(Ok((start, end))),
                    Err(error) => self.outcome = Some(Err(error)),
                }
            }
        } else { self.outcome = Some(Err(ContainerError::Truncated)); }
        Ok(Ok(Some(ContainerTurn { progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }, outcome: self.outcome })))
    }
}

#[cfg(test)]
#[path = "🧪️tests.rs"]
mod tests;
