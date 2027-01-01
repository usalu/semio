//! 📂️ Advances one scoped exact descriptor lookup at a time on the native I/O worker.

use crate::range_collector::NativeRangeCollector;
use crate::verified_blob::NativeBlobVerification;
use semio_framework_blob_folder::{BlobAddress, BlobError, ExactBlobFile};
use semio_framework_replication_mutation::{ByteTreeLink, ByteTreeReceiptVerifier};
use semio_framework_value::retained_clone::OriginalSourceTurnIdentity;
use semio_framework_value::retirement::{leaf, leaf_birth_bytes, Leaf, RetireOwned};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use std::mem::size_of;

/// 🧭️ The next action for one exact frontier link.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum NativeRangeSourceState {
    Probe,
    Admit,
    Exhausted,
    HandedOff,
}

/// 🗂️ Holds at most one opened descriptor from the authorized source list.
pub struct NativeRangeSourceProbe {
    source: OriginalSourceTurnIdentity,
    link: ByteTreeLink,
    length: usize,
    count: usize,
    next: usize,
    failed: bool,
    handed_off: bool,
    file: Option<ExactBlobFile>,
}

fn quote(bytes: usize) -> (RetirementDemand, u64) {
    (RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, bytes as u64)
}

fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

impl NativeRangeSourceProbe {
    /// 📏️ Quotes the fixed source cursor before birth.
    pub fn admission_quote() -> (RetirementDemand, u64) {
        quote(size_of::<Option<Self>>() + size_of::<ByteTreeLink>())
    }

    /// 🌱️ Binds a vacant cursor to this Source and its current frontier link.
    pub fn admit(
        collector: &NativeRangeCollector, count: usize, slot: &mut Option<Self>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        let source = collector.original_source();
        if effect.work_source_turn() != Some(source) || slot.is_some() {
            return Err(ValueError::invariant("native range source cursor has no vacant matching Source"));
        }
        let link = collector.next().ok_or_else(|| ValueError::invariant("native range frontier is complete"))?;
        let length = ByteTreeReceiptVerifier::expected_len(&link)
            .map_err(|_| ValueError::invariant("native range source extent is invalid"))?;
        let (demand, work) = Self::admission_quote();
        if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(Default::default()); }
        *slot = Some(Self { source, link, length, count, next: 0, failed: false, handed_off: false, file: None });
        Ok(progress(demand))
    }

    /// 🔢️ Reports whether to open, move the open descriptor, or stop.
    pub fn state(&self) -> NativeRangeSourceState {
        if self.handed_off { return NativeRangeSourceState::HandedOff; }
        if self.file.is_some() { return NativeRangeSourceState::Admit; }
        if self.next < self.count { NativeRangeSourceState::Probe } else { NativeRangeSourceState::Exhausted }
    }

    /// 🩺️ Indicates whether one of the probed copies could not be opened safely.
    pub fn had_open_error(&self) -> bool { self.failed }

    /// 📏️ Quotes one descriptor open and the receiving slot updates.
    pub fn open_quote() -> (RetirementDemand, u64) {
        let bytes = 2 * size_of::<Option<ExactBlobFile>>() + size_of::<usize>() + size_of::<bool>();
        quote(bytes)
    }

    fn check(&self, collector: &NativeRangeCollector, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn() != Some(self.source) || collector.original_source() != self.source {
            return Err(ValueError::invariant("native range source cursor Source changed"));
        }
        if collector.next() != Some(self.link) {
            return Err(ValueError::invariant("native range source cursor frontier changed"));
        }
        Ok(())
    }

    /// 👣️ Probes one authorized source; a denied step never opens or advances the cursor.
    pub fn open_next(
        &mut self, collector: &NativeRangeCollector, live: impl FnOnce() -> bool,
        open: impl FnOnce(usize, &BlobAddress, usize) -> Result<Option<ExactBlobFile>, BlobError>,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        self.check(collector, effect)?;
        if self.state() != NativeRangeSourceState::Probe || !live() { return Ok(Default::default()); }
        let (demand, work) = Self::open_quote();
        if !effect.funds(demand, work)? || !effect.performed(work)? { return Ok(Default::default()); }
        let index = self.next;
        self.next += 1;
        match open(index, &self.link.hash, self.length) {
            Ok(Some(file)) if file.starts_at(&self.link.hash, self.length) => self.file = Some(file),
            Ok(None) => {}
            _ => self.failed = true,
        }
        Ok(progress(demand))
    }

    /// 📏️ Quotes the descriptor move, verifier birth and cursor acknowledgement.
    pub fn verifier_quote() -> (RetirementDemand, u64) {
        let (mut demand, work) = NativeBlobVerification::admission_quote();
        demand.copy_bytes += size_of::<bool>();
        (demand, work + 1)
    }

    /// 🪪️ Moves the exact descriptor to the verifier only while the binding remains live.
    pub fn admit_verifier(
        &mut self, collector: &NativeRangeCollector, live: impl FnOnce() -> bool,
        slot: &mut Option<NativeBlobVerification>, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        self.check(collector, effect)?;
        if self.state() != NativeRangeSourceState::Admit || !live() { return Ok(Default::default()); }
        let (demand, work) = Self::verifier_quote();
        if !effect.funds(demand, work)? || !effect.performed(1)? { return Ok(Default::default()); }
        let mut accepted = NativeBlobVerification::admit(self.link, &mut self.file, slot, effect)?;
        if self.file.is_none() {
            accepted.copied_bytes += size_of::<bool>();
            self.handed_off = true;
        }
        Ok(accepted)
    }
}

impl RetireOwned for NativeRangeSourceProbe {
    type RetirementCursor = Leaf<Self>;
    fn retirement_seed(self) -> Self::RetirementCursor { leaf(self) }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(leaf_birth_bytes::<Self>()) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { size_of::<Self>() }
}

#[cfg(test)]
#[path = "🧪️range-source-probe.rs"]
mod tests;
