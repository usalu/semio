//! 📤️ Source-paid bounded collection from exact verified native blobs.
use crate::verified_blob::NativeBlobVerification;
use semio_framework_replication_mutation::{ByteReference, ByteTreeBoundedReader, ByteTreeLink, ByteTreeReader, ByteTreeReceiptRangeStep, BYTE_CHUNK_BYTES};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::OriginalSourceTurnIdentity;
use std::mem::size_of;

const COPY_BYTES: usize = 256;

/// 🧺️ Owns the authorized range frontier and unpublished output under one original Source turn.
pub struct NativeRangeCollector {
    source: OriginalSourceTurnIdentity,
    file: ByteReference,
    from: u64,
    to: u64,
    reader: ByteTreeBoundedReader,
    output: [u8; BYTE_CHUNK_BYTES],
    expected: usize,
    filled: usize,
    fragment: usize,
}

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn demand(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(d: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() } }

impl NativeRangeCollector {
    /// 📏️ Quotes the fixed receiving slot and frontier before birth.
    pub fn admission_quote() -> (RetirementDemand, u64) {
        let bytes = size_of::<Option<Self>>() + size_of::<ByteTreeBoundedReader>();
        (demand(bytes), bytes as u64)
    }

    /// 🌱️ Admits one nonempty bounded range into an already resident vacant slot.
    pub fn admit(file: ByteReference, from: u64, to: u64, slot: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if slot.is_some() { return Err(invalid("native range collector slot is occupied")); }
        let source = effect.work_source_turn().ok_or_else(|| invalid("native range collector has no original Source"))?;
        let geometry = ByteTreeReader::bounded_range_io_demand(&file, from, to).map_err(|_| invalid("native range extent is invalid"))?;
        if geometry.output_bytes == 0 { return Err(invalid("native range is empty")); }
        let (d, work) = Self::admission_quote();
        if !effect.funds(d, work)? || !effect.performed(work)? { return Ok(Default::default()); }
        let reader = ByteTreeBoundedReader::range(&file, from, to).map_err(|_| invalid("native range geometry changed").with_retained_progress(progress(d)))?;
        *slot = Some(Self { source, file, from, to, reader, output: [0; BYTE_CHUNK_BYTES], expected: geometry.output_bytes, filled: 0, fragment: 0 });
        Ok(progress(d))
    }

    /// ⏭️ Names the next blob which must be opened from the authorized exact source.
    pub fn next(&self) -> Option<ByteTreeLink> { self.reader.next() }

    /// 📐️ Quotes one verified frontier preparation and either a bounded copy or commit.
    pub fn next_quote(&self, blob: &NativeBlobVerification) -> Result<(RetirementDemand, u64), ValueError> {
        let verifier = blob.verified().ok_or_else(|| invalid("native range requires exact verified EOF"))?;
        let (stage, work) = verifier.handoff_quote(&self.reader)?;
        let copy = COPY_BYTES + 2 * size_of::<usize>();
        let commit = 3 * size_of::<ByteTreeReceiptRangeStep<'static, 'static>>() + size_of::<usize>();
        let extra = copy.max(commit);
        let bytes = stage.copy_bytes.checked_add(extra).ok_or_else(|| invalid("native range quote overflow"))?;
        let work = work.checked_add(extra as u64).ok_or_else(|| invalid("native range work overflow"))?;
        Ok((demand(bytes), work))
    }

    /// 👣️ Copies at most 256 verified output bytes or commits one fully copied frontier.
    pub fn step(&mut self, blob: &NativeBlobVerification, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        self.step_with_frontier(blob, effect).map(|(_, progress)| progress)
    }

    pub(crate) fn step_with_frontier(&mut self, blob: &NativeBlobVerification, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), ValueError> {
        if effect.work_source_turn() != Some(self.source) { return Err(invalid("native range original Source changed")); }
        let (whole, work) = self.next_quote(blob)?;
        if effect.grant().maximum_items < 2 || !effect.funds(whole, work)? { return Ok((false, Default::default())); }
        let verifier = blob.verified().ok_or_else(|| invalid("native range verified EOF disappeared"))?;
        let (stage, staged) = verifier.prepare_handoff(&mut self.reader, effect)?;
        let Some(mut stage) = stage else { return Ok((false, staged)); };
        if let Some(part) = stage.output() {
            if self.fragment > part.len() { return Err(invalid("native range fragment changed").with_retained_progress(staged)); }
            if self.fragment < part.len() {
                let take = (part.len() - self.fragment).min(COPY_BYTES);
                let end = self.filled.checked_add(take).filter(|end| *end <= self.expected).ok_or_else(|| invalid("native range output overflow").with_retained_progress(staged))?;
                let d = demand(take + 2 * size_of::<usize>());
                let copy_work = d.copy_bytes as u64;
                if !effect.funds(d, copy_work).map_err(|error| error.with_retained_progress(staged))? { return Ok((false, staged)); }
                if !effect.performed(copy_work).map_err(|error| error.with_retained_progress(staged))? { return Ok((false, staged)); }
                self.output[self.filled..end].copy_from_slice(&part[self.fragment..self.fragment + take]);
                self.filled = end;
                self.fragment += take;
                return staged.checked_add(progress(d)).map(|paid| (false, paid));
            }
        } else if self.fragment != 0 {
            return Err(invalid("native range frontier changed during a fragment").with_retained_progress(staged));
        }
        let (commit, _) = stage.commit_quote();
        if commit.copy_bytes > whole.copy_bytes.saturating_sub(staged.copied_bytes) {
            return Err(invalid("native range commit quote exceeds its reserved bound").with_retained_progress(staged));
        }
        let (done, committed) = stage.commit(effect).map_err(|error| {
            let total = staged.saturating_add(error.retained_progress());
            error.with_retained_progress(total)
        })?;
        if done { self.fragment = 0; }
        staged.checked_add(committed).map(|paid| (done, paid))
    }

    pub(crate) fn original_source(&self) -> OriginalSourceTurnIdentity { self.source }
    pub(crate) fn descriptor(&self) -> (ByteReference, u64, u64) { (self.file, self.from, self.to) }

    /// 📊️ The already paid output held privately, including an uncommitted fragment.
    pub fn collected(&self) -> usize { self.filled }

    /// 🔐️ Borrows output only after every exact blob and frontier has completed; document authority remains external.
    pub fn ready_bytes(&self) -> Option<&[u8]> {
        (self.reader.next().is_none() && self.fragment == 0 && self.filled == self.expected).then_some(&self.output[..self.filled])
    }
}

impl semio_framework_value::retirement::RetireOwned for NativeRangeCollector {
    type RetirementCursor = semio_framework_value::retirement::Leaf<Self>;
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::leaf(self) }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(semio_framework_value::retirement::leaf_birth_bytes::<Self>()) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { size_of::<Self>() }
}

#[cfg(test)]
#[path = "🧪️range-collector.rs"]
mod tests;
