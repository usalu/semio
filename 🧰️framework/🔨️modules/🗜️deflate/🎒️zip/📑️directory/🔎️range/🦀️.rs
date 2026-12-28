//! 🔎️ Budgeted local-header validation after package path admission.
use super::*;

/// 🧾️ Actual local-header reads and at most one validated entry.
#[derive(Clone, Debug, Default)]
pub struct ZipEntryRangeProgress { pub reads: usize, pub items: usize, pub copy_bytes: usize, pub work: usize, pub entry: Option<ZipIndexedEntry>, pub done: bool }

/// 📍️ Owns one unvalidated central entry while its local range is checked.
pub struct ZipEntryRangeCursor { pub(super) entry: Option<ZipIndexedEntry>, pub(super) bytes: [u8; 30], pub(super) filled: usize, pub(super) error: Option<ZipDirectoryError> }
impl ZipEntryRangeCursor {
    /// 📬️ Whether the next byte can deliver the validated entry.
    pub const fn next_entry_may_emit(&self) -> bool { self.filled == 29 && self.entry.is_some() }
    pub fn next_copy_byte_demand(&self) -> usize { 1 + if self.filled == 29 { std::mem::size_of::<ZipIndexedEntry>() + std::mem::size_of::<Option<ZipIndexedEntry>>() } else { 0 } }
    pub const fn next_capacity_byte_demand(&self) -> usize { 0 }
    pub const fn next_close_release_byte_demand(&self) -> usize { 0 }
    pub fn next_step_budget(&self, read_work: usize) -> Option<ZipDirectoryBudget> {
        if self.entry.is_none() || self.error.is_some() { return None; }
        Some(ZipDirectoryBudget { reads: 1, items: 1, copy_bytes: self.next_copy_byte_demand(), work: read_work.checked_add(1)?, read_work })
    }
    fn fail(&mut self, error: ZipDirectoryError) -> ZipDirectoryError { self.error = Some(error); error }

    /// ⏩️ Checks a local header with exact source read and work receipts and a phase-specific copy quote.
    pub fn advance<S: ByteReadSource + ?Sized>(&mut self, source: &S, budget: ZipDirectoryBudget, continue_work: &mut dyn FnMut() -> bool) -> (ZipEntryRangeProgress, Result<(), ZipDirectoryError>) {
        let mut step = ZipEntryRangeProgress::default();
        if let Some(error) = self.error { return (step, Err(error)); }
        let Some(entry) = self.entry.as_ref() else { step.done = true; return (step, Ok(())) };
        if source.byte_len() != entry.source_len { let error = self.fail(ZipDirectoryError::SourceChanged); return (step, Err(error)); }
        let Some(cost) = budget.read_work.checked_add(1) else { let error = self.fail(ZipDirectoryError::InvalidBudget); return (step, Err(error)); };
        while step.reads < budget.reads && step.items < budget.items && budget.work - step.work >= cost && continue_work() {
            let copy = self.next_copy_byte_demand(); if budget.copy_bytes - step.copy_bytes < copy { break; }
            let Some(entry) = self.entry.as_ref() else { step.done = true; return (step, Ok(())) };
            let Some(byte) = entry.local_at.checked_add(self.filled).and_then(|index| source.byte_at(index)) else { let error = self.fail(ZipDirectoryError::Truncated); return (step, Err(error)); };
            step.reads += 1; step.items += 1; step.copy_bytes += copy; step.work += cost;
            self.bytes[self.filled] = byte; self.filled += 1;
            if self.filled == 30 {
                if u32_at(&self.bytes, 0) != LOCAL_HEADER { let error = self.fail(ZipDirectoryError::Signature); return (step, Err(error)); }
                let tail = 30 + usize::from(u16_at(&self.bytes, 26)) + usize::from(u16_at(&self.bytes, 28));
                let Some(start) = entry.local_at.checked_add(tail) else { let error = self.fail(ZipDirectoryError::Truncated); return (step, Err(error)); };
                let Some(end) = start.checked_add(entry.compressed_len as usize).filter(|end| *end <= self.entry.as_ref().unwrap().source_len) else { let error = self.fail(ZipDirectoryError::Truncated); return (step, Err(error)); };
                let mut entry = self.entry.take().unwrap(); entry.data = Some(start..end); step.entry = Some(entry); step.done = true; return (step, Ok(()));
            }
        }
        (step, Ok(()))
    }
}
