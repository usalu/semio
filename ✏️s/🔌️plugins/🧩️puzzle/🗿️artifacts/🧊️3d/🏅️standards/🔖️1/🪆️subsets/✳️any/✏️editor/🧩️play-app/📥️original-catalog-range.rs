//! 📥️ Original picker loan for the Puzzle3D ranged catalog reader.

use semio_framework_job::{OriginalSourceBinding, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetirementDemand, ValueError, paged::{ByteReadSource, PagedBytes}};
use semio_plugin::original_media::{OriginalGuestMediaInput, OriginalMediaLoan};
use semio_s_artifact_puzzle_3d_io::catalog_bundles::staged::{StagedPages, ranged::{RangeSource, RangedCatalog}};

const MAX_READ: usize = 512;

/// 🪢️ Names the original picker owner and its backing under one live source binding.
pub(super) struct OriginalCatalogLoan { binding: OriginalSourceBinding, owner: usize, first: usize, extent: usize, ready: bool }

/// 📏️ Describes the bound source without granting a read.
pub(super) struct OriginalCatalogDescriptor { owner: usize, extent: usize }
impl RangeSource for OriginalCatalogDescriptor {
    fn identity(&self) -> u64 { self.owner as u64 }
    fn extent(&self) -> usize { self.extent }
    fn read_at(&mut self, _: usize, _: &mut [u8]) -> Result<(), &'static str> { Err("original-source-not-borrowed") }
}

struct PaidRange<'a, 'b, const N: usize> { source: &'a PagedBytes<N>, owner: usize, cx: &'a mut StepContext<'b>, failure: Option<OriginalTurnFailure> }
impl<const N: usize> RangeSource for PaidRange<'_, '_, N> {
    fn identity(&self) -> u64 { self.owner as u64 }
    fn extent(&self) -> usize { self.source.byte_len() }
    fn maximum_read(&self) -> usize { MAX_READ }
    fn read_at(&mut self, offset: usize, output: &mut [u8]) -> Result<(), &'static str> {
        let Some(end) = offset.checked_add(output.len()).filter(|end| *end <= self.source.byte_len()) else { return Err("original-source-range"); };
        let depth = match self.source.retained_bytes().next_get_depth_demand(offset.min(end.saturating_sub(1))) {
            Ok(value) => value.max(1),
            Err(error) => { self.failure = Some(ValueError::from(error).into()); return Err("original-source-fault"); }
        };
        let Some(work) = (output.len() as u64).checked_add(2).and_then(|bytes| bytes.checked_mul(depth as u64 + 1)) else { return Err("original-source-range"); };
        let demand = RetirementDemand { copy_bytes: output.len(), depth, ..Default::default() };
        if self.cx.should_yield() || self.cx.is_cancelled() || self.cx.fuel_remaining() < work || !self.cx.retained_work_can_enter(demand) { return Err("source-not-funded"); }
        match self.cx.charge_retained_item(output.len(), 0, 0) {
            Ok(true) => {}, Ok(false) => return Err("source-not-funded"),
            Err(error) => { self.failure = Some(error.into()); return Err("original-source-fault"); }
        }
        if !self.cx.charge_work_units(work) { return Err("source-not-funded"); }
        if self.source.read_bytes(offset, output) != output.len() { return Err("original-source-range"); }
        Ok(())
    }
}

impl OriginalCatalogLoan {
    /// 🌱️ Binds the exact original picker, source operation, first page and extent.
    pub(super) fn bind<T, const N: usize>(input: &mut OriginalGuestMediaInput<T, N>, live: OriginalMediaLoan<'_>, cx: &mut StepContext<'_>) -> Result<Option<Self>, OriginalTurnFailure> {
        if cx.is_cancelled() || cx.should_yield() { return Ok(None); }
        let owner = input as *const _ as usize;
        let Some(received) = input.current_input(live, cx)? else { return Ok(None) };
        let source = received.bytes.original().ok_or_else(|| ValueError::invariant("catalog original source is closing"))?;
        let extent = source.byte_len();
        let first = source.contiguous_fragment(0).map(|part| part.as_ptr() as usize).ok_or_else(|| ValueError::invariant("catalog original source is empty"))?;
        let depth = source.retained_bytes().next_get_depth_demand(0).map_err(ValueError::from)?.max(1);
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth, ..Default::default() };
        let work = (depth as u64 + 1).saturating_mul(2);
        if cx.fuel_remaining() < work || !cx.retained_work_can_enter(demand) { return Ok(None); }
        if !cx.charge_retained_item(demand.copy_bytes, 0, 0)? || !cx.charge_work_units(work) { return Ok(None); }
        Ok(Some(Self { binding: OriginalSourceBinding::borrow(cx), owner, first, extent, ready: false }))
    }

    /// 📏️ Provides only the fixed identity and extent needed to initialize the ranged reader.
    pub(super) fn descriptor(&self) -> OriginalCatalogDescriptor { OriginalCatalogDescriptor { owner: self.owner, extent: self.extent } }

    /// ⏭️ Advances one source-funded read while revalidating the picker before and after the turn.
    pub(super) fn advance<T, const N: usize, S: StagedPages>(&mut self, input: &mut OriginalGuestMediaInput<T, N>, live: OriginalMediaLoan<'_>, reader: &mut RangedCatalog<S>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.binding.matches(cx) || self.owner != input as *const _ as usize || cx.is_cancelled() { reader.cancel(); return Err(ValueError::invariant("catalog original source changed").into()); }
        if cx.should_yield() { return Ok(false); }
        let received = match input.current_input(live, cx) { Ok(Some(value)) => value, Ok(None) => return Ok(false), Err(error) => { reader.cancel(); return Err(error); } };
        let Some(source) = received.bytes.original() else { reader.cancel(); return Err(ValueError::invariant("catalog original source is closing").into()); };
        if source.byte_len() != self.extent || source.contiguous_fragment(0).map(|part| part.as_ptr() as usize) != Some(self.first) { reader.cancel(); return Err(ValueError::invariant("catalog original backing changed").into()); }
        if !self.ready {
            let mut range = PaidRange { source, owner: self.owner, cx, failure: None };
            let result = reader.advance(&mut range);
            let failure = range.failure.take();
            if let Some(error) = failure { reader.cancel(); return Err(error); }
            self.ready = result.map_err(ValueError::invariant)?;
        }
        let received = match input.current_input(live, cx) { Ok(Some(value)) => value, Ok(None) => return Ok(false), Err(error) => { reader.cancel(); return Err(error); } };
        let Some(source) = received.bytes.original() else { reader.cancel(); return Err(ValueError::invariant("catalog original source is closing").into()); };
        if !self.binding.matches(cx) || source.byte_len() != self.extent || source.contiguous_fragment(0).map(|part| part.as_ptr() as usize) != Some(self.first) { reader.cancel(); return Err(ValueError::invariant("catalog original backing changed").into()); }
        Ok(self.ready)
    }
}
