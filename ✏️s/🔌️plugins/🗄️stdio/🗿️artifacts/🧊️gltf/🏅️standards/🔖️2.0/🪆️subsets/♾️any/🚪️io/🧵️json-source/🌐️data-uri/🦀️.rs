//! 🌐️ Paid bounded output of an embedded buffer URI over immutable original bytes.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, ValueError};
use std::mem::size_of;

pub(super) const PREFIX_TEXT: &str = "data:application/octet-stream;base64,";
const PREFIX: &[u8] = PREFIX_TEXT.as_bytes();
const MAXIMUM_PAGE_BYTES: usize = 4096;

pub struct UriStep {
    pub written: usize,
    pub progress: RetainedCloneProgress,
}

pub(super) struct EmbeddedBufferUri<'a> {
    bytes: &'a [u8],
    position: usize,
    length: usize,
}

impl<'a> EmbeddedBufferUri<'a> {
    pub(super) fn new(bytes: &'a [u8]) -> Option<Self> {
        let groups = (bytes.len() / 3).checked_add(usize::from(bytes.len() % 3 != 0))?;
        let length = groups.checked_mul(4)?.checked_add(PREFIX.len())?;
        Some(Self { bytes, position: 0, length })
    }

    pub(super) fn resume(bytes: &'a [u8], position: usize) -> Option<Self> {
        let mut cursor = Self::new(bytes)?;
        if position > cursor.length { return None; }
        cursor.position = position;
        Some(cursor)
    }

    pub(super) fn source_ptr(&self) -> *const u8 { self.bytes.as_ptr() }
    pub(super) fn position(&self) -> usize { self.position }
    pub(super) fn len(&self) -> usize { self.length }
    pub(super) fn is_complete(&self) -> bool { self.position == self.length }

    pub(super) fn advance(
        &mut self,
        output: &mut [u8],
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<UriStep, ValueError> {
        let pending = || UriStep { written: 0, progress: RetainedCloneProgress::default() };
        let grant = effect.grant();
        if self.is_complete() || output.is_empty() || grant.maximum_items == 0 || grant.maximum_depth == 0
            || effect.remaining_work_units()? == 0
        {
            return Ok(pending());
        }
        let scratch = if self.position < PREFIX.len() { 0 } else { 4 };
        let metadata = size_of::<usize>() + scratch;
        let allowed = grant.maximum_copy_bytes.saturating_sub(metadata).min(output.len()).min(MAXIMUM_PAGE_BYTES);
        if allowed == 0 { return Ok(pending()); }
        let written;
        if self.position < PREFIX.len() {
            written = allowed.min(PREFIX.len() - self.position);
            if !effect.performed(1)? { return Ok(pending()); }
            output[..written].copy_from_slice(&PREFIX[self.position..self.position + written]);
        } else {
            let encoded = self.position - PREFIX.len();
            let offset = encoded % 4;
            let quanta = usize::try_from(effect.remaining_work_units()?.saturating_sub(1)).unwrap_or(usize::MAX);
            written = allowed.min(quanta.saturating_mul(4).saturating_sub(offset)).min(self.length - self.position);
            if written == 0 { return Ok(pending()); }
            let groups = (offset + written).div_ceil(4);
            if !effect.performed(1 + groups as u64)? { return Ok(pending()); }
            let mut at = 0;
            while at < written {
                let position = encoded + at;
                let start = (position / 4) * 3;
                let offset = position % 4;
                let count = (self.bytes.len() - start).min(3);
                let word = semio_framework_value::bytes::base64_word(&self.bytes[start..start + count]);
                let n = (written - at).min(4 - offset);
                output[at..at + n].copy_from_slice(&word[offset..offset + n]);
                at += n;
            }
        }
        self.position += written;
        Ok(UriStep {
            written,
            progress: RetainedCloneProgress { copied_items: 1, copied_bytes: metadata + written, ..Default::default() },
        })
    }
}
