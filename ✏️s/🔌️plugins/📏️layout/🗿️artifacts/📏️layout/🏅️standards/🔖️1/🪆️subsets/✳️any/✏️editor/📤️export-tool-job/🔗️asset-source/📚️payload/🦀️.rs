//! 📚️ A borrowed byte view over an already retained worker payload.
use semio_framework_job_payload::RetainedJobPayload;
use semio_framework_value::{ByteReadSource, ValueError};
use super::{PackageAssetBytes, PackageAssetPosition};

/// 🪢️ Borrows existing immutable pages; this view issues no source or retirement authority.
pub struct RetainedPayloadBytes<'a> { payload: &'a RetainedJobPayload }

impl<'a> RetainedPayloadBytes<'a> {
    /// 🌱️ The caller must keep the original payload and its source owner alive while lending this view.
    pub fn new(payload: &'a RetainedJobPayload) -> Self { Self { payload } }
}

impl PackageAssetBytes for RetainedPayloadBytes<'_> {
    fn copy_asset_step(&self, offset: usize, output: &mut [u8], position: &mut PackageAssetPosition) -> Result<Option<usize>, ValueError> {
        if offset >= self.payload.len() || output.is_empty() { return Err(ValueError::invariant("package asset offset changed")); }
        if offset < position.base { *position = PackageAssetPosition::default(); return Ok(None); }
        let page = self.payload.page(position.page).ok_or_else(|| ValueError::invariant("package asset page is missing"))?;
        let end = position.base.checked_add(page.len()).ok_or_else(|| ValueError::invariant("package asset extent overflow"))?;
        if offset >= end {
            position.page += 1;
            position.base = end;
            return Ok(None);
        }
        let at = offset - position.base;
        let count = (page.len() - at).min(output.len());
        output[..count].copy_from_slice(&page[at..at + count]);
        Ok(Some(count))
    }
}

impl ByteReadSource for RetainedPayloadBytes<'_> {
    fn byte_len(&self) -> usize { self.payload.len() }
    fn contiguous_bytes(&self) -> Option<&[u8]> {
        if self.payload.is_empty() { Some(&[]) } else { self.payload.single_page() }
    }
    fn byte_at(&self, index: usize) -> Option<u8> {
        let mut byte = [0];
        (self.read_bytes(index, &mut byte) == 1).then_some(byte[0])
    }
    fn read_bytes(&self, offset: usize, output: &mut [u8]) -> usize {
        if offset >= self.payload.len() || output.is_empty() { return 0; }
        let mut start = 0usize;
        let mut written = 0usize;
        for index in 0..self.payload.page_count() {
            let Some(page) = self.payload.page(index) else { break; };
            let Some(end) = start.checked_add(page.len()) else { break; };
            if offset < end {
                let at = offset.saturating_sub(start);
                let count = (page.len() - at).min(output.len() - written);
                output[written..written + count].copy_from_slice(&page[at..at + count]);
                written += count;
                if written == output.len() { break; }
            }
            start = end;
        }
        written
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
