//! 📖️ Bounded borrowed traversal of immutable original content leaves.
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::ByteBuffer;

/// 🧭️ Traverses one immutable content owner without assembling its leaves.
#[derive(Clone)]
pub struct OriginalLeafReader {
    source: usize,
    leaves: usize,
    leaf: usize,
    offset: usize,
    copied: usize,
    maximum: usize,
    current: Option<(usize, usize)>,
}

/// ⚠️ An original source changed or exceeded its configured bound.
#[derive(Debug, PartialEq, Eq)]
pub enum OriginalLeafError { SourceChanged, Limit }

impl OriginalLeafReader {
    /// 📥️ Binds the cursor to an immutable leaf collection without scanning it.
    pub fn new(source: &[ByteBuffer], maximum: usize) -> Self {
        Self { source: source.as_ptr() as usize, leaves: source.len(), leaf: 0, offset: 0, copied: 0, maximum, current: None }
    }

    /// 📊️ Reports the number of source bytes visited so far.
    pub fn copied(&self) -> usize { self.copied }

    /// ✅️ Reports whether all leaves have been visited.
    pub fn is_complete(&self) -> bool { self.leaf == self.leaves }

    /// 🪜️ Borrows at most the funded byte count, visiting at most one leaf per turn.
    pub fn advance<'a>(&mut self, source: &'a [ByteBuffer], budget: usize) -> Result<Option<&'a [u8]>, OriginalLeafError> {
        if source.as_ptr() as usize != self.source || source.len() != self.leaves { return Err(OriginalLeafError::SourceChanged); }
        if budget == 0 || self.is_complete() { return Ok(None); }
        let bytes = &source[self.leaf].0;
        let identity = (bytes.as_ptr() as usize, bytes.len());
        if self.current.is_some_and(|current| current != identity) { return Err(OriginalLeafError::SourceChanged); }
        self.current = Some(identity);
        let count = budget.min(bytes.len() - self.offset);
        if count > self.maximum.saturating_sub(self.copied) { return Err(OriginalLeafError::Limit); }
        let start = self.offset;
        self.offset += count;
        self.copied += count;
        if self.offset == bytes.len() { self.leaf += 1; self.offset = 0; self.current = None; }
        Ok(Some(&bytes[start..start + count]))
    }
}


use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError, ValueRefusalKind, paged::PagedBytes, retirement::controlled::ControlledRetirement};
use std::mem::size_of;

type OriginalPages = PagedBytes<{64 * 1024 * 1024}>;
type OriginalDonor = ControlledRetirement<OriginalPages>;

/// 📦️ A funded page owner for one immutable original, including partial cancellation custody.
pub struct OriginalPagedSource {
    reader: OriginalLeafReader,
    pages: OriginalDonor,
    transferred: bool,
}

impl OriginalPagedSource {
    /// 🌱️ Starts an empty, allocation-free owner.
    pub fn new(source: &[ByteBuffer], maximum: usize) -> Self {
        Self { reader: OriginalLeafReader::new(source, maximum.min(64 * 1024 * 1024)), pages: ControlledRetirement::retain(OriginalPages::default()), transferred: false }
    }

    /// 📊️ Reports traversed bytes and completion.
    pub fn progress(&self) -> (usize, bool) { (self.reader.copied(), self.reader.is_complete()) }

    fn failure() -> ValueError { ValueError::invariant("original leaf paging state is inconsistent") }

    fn source_error(error: OriginalLeafError) -> ValueError {
        match error {
            OriginalLeafError::SourceChanged => ValueError::invariant("original photo source changed while its leaves were borrowed"),
            OriginalLeafError::Limit => ValueError::literal(ValueRefusalKind::InvalidValue, "original photo exceeds the supported byte limit"),
        }
    }

    /// 📐️ Quotes one source traversal, backing reservation, or byte-span copy.
    pub fn demand(&self, source: &[ByteBuffer]) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        if self.transferred || self.reader.is_complete() { return Ok(None); }
        let mut next = self.reader.clone();
        let bytes = next.advance(source, 4096).map_err(Self::source_error)?.ok_or_else(Self::failure)?;
        if bytes.is_empty() {
            return Ok(Some((RetirementDemand { copy_bytes: size_of::<OriginalLeafReader>(), depth: 1, ..Default::default() }, 1)));
        }
        let pages = self.pages.original().ok_or_else(Self::failure)?;
        if pages.reserved_byte_slots() == 0 { return Ok(Some((pages.byte_backing_demand()?, pages.byte_backing_work()?))); }
        let (_, mut demand, work) = pages.retained_bytes().reserved_byte_span_quote(bytes.len()).map_err(ValueError::from)?;
        demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<OriginalLeafReader>()).ok_or_else(Self::failure)?;
        Ok(Some((demand, work.checked_add(1).ok_or_else(Self::failure)?)))
    }

    /// 🪜️ Advances only after the actual work and allocation grants admit the selected operation.
    pub fn advance(&mut self, source: &[ByteBuffer], effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        let Some((demand, work)) = self.demand(source)? else { return Ok(None) };
        if !effect.funds(demand, work)? { return Ok(None); }
        let mut next = self.reader.clone();
        let bytes = next.advance(source, 4096).map_err(Self::source_error)?.ok_or_else(Self::failure)?;
        if bytes.is_empty() {
            if !effect.performed(1)? { return Err(Self::failure()); }
            self.reader = next;
            return Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: size_of::<OriginalLeafReader>(), ..Default::default() }));
        }
        let pages = self.pages.original_mut().ok_or_else(Self::failure)?;
        if pages.reserved_byte_slots() == 0 { return pages.reserve_byte_backing_funded(effect).map(Some); }
        let (count, _, _) = pages.retained_bytes().reserved_byte_span_quote(bytes.len()).map_err(ValueError::from)?;
        if !effect.performed(1)? { return Err(Self::failure()); }
        let grant = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: effect.grant().maximum_copy_bytes - size_of::<OriginalLeafReader>(), ..effect.grant() };
        let outcome = pages.retained_bytes_mut().append_reserved_byte_span_effect(&bytes[..count], &mut effect.nested(grant));
        let Some((written, mut receipt)) = outcome.result? else { return Err(Self::failure()); };
        let mut committed = self.reader.clone();
        committed.advance(source, written).map_err(Self::source_error)?.ok_or_else(Self::failure)?;
        self.reader = committed;
        receipt.copied_bytes += size_of::<OriginalLeafReader>();
        Ok(Some(receipt))
    }

    /// 📄️ Lends the already retained original pages to bounded metadata work.
    pub(super) fn completed_pages(&self) -> Option<&OriginalPages> {
        self.reader.is_complete().then(|| self.pages.original()).flatten()
    }

    /// 📏️ Quotes the ownership move for decoder admission or controlled cancellation.
    pub fn donor_demand(&self) -> Option<(RetirementDemand, u64)> {
        (!self.transferred).then_some((RetirementDemand { copy_bytes: size_of::<OriginalDonor>(), depth: 1, ..Default::default() }, 1))
    }

    /// 📤️ Transfers complete pages for decoder admission.
    pub fn take_complete_donor(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(OriginalDonor, RetainedCloneProgress)>, ValueError> {
        if !self.reader.is_complete() { return Ok(None); }
        self.take_donor(effect)
    }

    /// ♻️ Transfers partial pages for caller-controlled cancellation.
    pub fn take_cancellation_donor(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(OriginalDonor, RetainedCloneProgress)>, ValueError> {
        self.take_donor(effect)
    }

    fn take_donor(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(OriginalDonor, RetainedCloneProgress)>, ValueError> {
        let Some((demand, work)) = self.donor_demand() else { return Ok(None) };
        if !effect.funds(demand, work)? { return Ok(None); }
        if !effect.performed(work)? { return Err(Self::failure()); }
        self.transferred = true;
        Ok(Some((std::mem::replace(&mut self.pages, ControlledRetirement::empty()), RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })))
    }
}

#[path = "🖼️original-decode.rs"]
pub(crate) mod original_decode;
#[path = "🔻️original-reduce.rs"]
pub(crate) mod original_reduce;
#[path = "🗜️original-png.rs"]
pub(crate) mod original_png;
#[path = "🧵️original-job.rs"]
pub(crate) mod original_job;

