//! 📤️ Paid fixed-source fragments for a verified native range.
use crate::range_collector::NativeRangeCollector;
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use semio_framework_value::retained_clone::OriginalSourceTurnIdentity;
use std::mem::size_of;

const FRAGMENT_BYTES: usize = 256;

/// 🧺️ Keeps one complete verified range resident until its source cursor is retired.
pub struct NativeRangeHandback {
    source: OriginalSourceTurnIdentity,
    collector: NativeRangeCollector,
    length: usize,
    offset: usize,
}

/// 🪢️ Lends one bounded slice without advancing the resident source.
pub struct NativeRangeFragment<'a> {
    owner: &'a mut NativeRangeHandback,
    start: usize,
    end: usize,
    active: bool,
}

fn invalid(message: &'static str) -> ValueError { ValueError::invariant(message) }
fn demand(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn progress(d: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, ..Default::default() } }

impl NativeRangeHandback {
    /// 📏️ Quotes the fixed source and both resident slot moves.
    pub fn admission_quote() -> (RetirementDemand, u64) {
        let bytes = size_of::<Option<Self>>() + size_of::<Option<NativeRangeCollector>>();
        (demand(bytes), bytes as u64)
    }

    /// 🪪️ Moves a complete collector only into an empty Source-owned slot.
    pub fn admit(input: &mut Option<NativeRangeCollector>, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        if output.is_some() { return Err(invalid("native range handback slot is occupied")); }
        let source = effect.work_source_turn().ok_or_else(|| invalid("native range handback has no original Source"))?;
        let collector = input.as_ref().ok_or_else(|| invalid("native range collector is absent"))?;
        if collector.original_source() != source { return Err(invalid("native range handback Source changed")); }
        let length = collector.ready_bytes().ok_or_else(|| invalid("native range collector is incomplete"))?.len();
        let (d, work) = Self::admission_quote();
        if !effect.funds(d, work)? || !effect.performed(work)? { return Ok(Default::default()); }
        let collector = input.take().ok_or_else(|| invalid("native range collector disappeared").with_retained_progress(progress(d)))?;
        *output = Some(Self { source, collector, length, offset: 0 });
        Ok(progress(d))
    }

    /// 📏️ Quotes the fixed borrowed fragment stage.
    pub fn prepare_quote(&self) -> (RetirementDemand, u64) {
        let bytes = 3 * size_of::<NativeRangeFragment<'static>>();
        (demand(bytes), bytes as u64)
    }

    /// 🪢️ Prepares one paid borrowed slice; dropping it leaves the source cursor unchanged.
    pub fn prepare<'a>(&'a mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(Option<NativeRangeFragment<'a>>, RetainedCloneProgress), ValueError> {
        if effect.work_source_turn() != Some(self.source) { return Err(invalid("native range handback Source changed")); }
        if self.offset == self.length { return Ok((None, Default::default())); }
        let (d, work) = self.prepare_quote();
        if !effect.funds(d, work)? || !effect.performed(work)? { return Ok((None, Default::default())); }
        let start = self.offset;
        let end = (start + FRAGMENT_BYTES).min(self.length);
        Ok((Some(NativeRangeFragment { owner: self, start, end, active: true }), progress(d)))
    }

    pub(crate) fn binding(&self) -> (OriginalSourceTurnIdentity, semio_framework_replication_mutation::ByteReference, u64, u64) {
        let (file, from, to) = self.collector.descriptor();
        (self.source, file, from, to)
    }

    /// 📏️ Quotes the fixed acknowledgement without creating a fragment.
    pub fn fragment_commit_quote() -> (RetirementDemand, u64) {
        let bytes = size_of::<usize>() + size_of::<bool>();
        (demand(bytes), bytes as u64)
    }

    /// 📏️ The exact number of bytes retained in this source.
    pub fn len(&self) -> usize { self.length }

    /// 📍️ The acknowledged source offset; this does not certify external delivery.
    pub fn offset(&self) -> usize { self.offset }

    /// 🏁️ All source fragments were acknowledged; document authority and the recipient remain external.
    pub fn is_drained(&self) -> bool { self.offset == self.length }
}

impl NativeRangeFragment<'_> {
    /// 📤️ Borrows the staged range while its complete original collector stays resident.
    pub fn bytes(&self) -> Option<&[u8]> {
        if !self.active { return None; }
        self.owner.collector.ready_bytes().and_then(|bytes| bytes.get(self.start..self.end))
    }

    /// 📏️ Quotes the cursor and stage control update.
    pub fn commit_quote(&self) -> (RetirementDemand, u64) {
        NativeRangeHandback::fragment_commit_quote()
    }

    /// ✅️ Records the caller acknowledgement; recipient payment and custody remain external obligations.
    pub fn commit(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<(bool, RetainedCloneProgress), ValueError> {
        if effect.work_source_turn() != Some(self.owner.source) { return Err(invalid("native range fragment Source changed")); }
        if !self.active || self.owner.offset != self.start { return Err(invalid("native range fragment is no longer active")); }
        let (d, work) = self.commit_quote();
        if !effect.funds(d, work)? || !effect.performed(work)? { return Ok((false, Default::default())); }
        self.owner.offset = self.end;
        self.active = false;
        Ok((true, progress(d)))
    }
}

impl semio_framework_value::retirement::RetireOwned for NativeRangeHandback {
    type RetirementCursor = semio_framework_value::retirement::Leaf<Self>;
    fn retirement_seed(self) -> Self::RetirementCursor { semio_framework_value::retirement::leaf(self) }
    fn retirement_birth_bytes(&self) -> Option<usize> { Some(semio_framework_value::retirement::leaf_birth_bytes::<Self>()) }
    fn retirement_cold_bytes(&self) -> Option<usize> { None }
    fn controlled_retirement_supported() -> bool { true }
    fn retirement_element_copy_bytes() -> usize { size_of::<Self>() }
}
