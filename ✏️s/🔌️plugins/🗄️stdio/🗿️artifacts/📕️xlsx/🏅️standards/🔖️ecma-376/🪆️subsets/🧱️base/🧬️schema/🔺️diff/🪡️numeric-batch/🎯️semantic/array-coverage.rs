//! 📏️ Original-bound array exclusion and controlled storage for a numeric batch.

use crate::{
    coordinate::{NumericCoordinateSource, NumericWorksheetSources, batch::OriginalBatchCoordinateSelection},
    effect::{OriginalNumericSourcesBinding, fixed, paid, progress},
};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::cell_address::array_groups::{
    ArrayGroupStatus, ArrayPointExclusionCursor, OverlapStorage,
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::vocabulary::rectangle_overlap::{ArrayOverlapSweep, growth::OverlapGrowth};
use std::mem::size_of;

/// 🧮 Validates the original numeric coordinates against every original array.
pub struct OriginalArrayExclusion {
    source: OriginalNumericSourcesBinding,
    cursor: ArrayPointExclusionCursor,
    pending: Option<OverlapStorage>,
    complete: bool,
    refused: bool,
    closing: bool,
}

/// 🛡️ Shows that a completed exact source scan found no selected point inside an array.
pub struct OriginalArrayExclusionProof { source: OriginalNumericSourcesBinding }

impl OriginalArrayExclusionProof {
    pub(super) fn verify(&self, source: &OriginalNumericSourcesBinding) -> Result<(), ValueError> {
        if self.source != *source { return Err(invalid()); }
        Ok(())
    }
}

impl OriginalArrayExclusion {
    /// 📏 Quotes fixed initialization from the completed original coordinate scan.
    pub fn receive_demand() -> RetirementDemand { fixed(size_of::<Option<Self>>()) }

    /// 🌱 Binds the ongoing array scan to the worksheet and mutation whose coordinates were checked.
    pub fn receive<M: NumericCoordinateSource>(sources: &NumericWorksheetSources<'_, M>, coordinates: &OriginalBatchCoordinateSelection, output: &mut Option<Self>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        paid(effect, Self::receive_demand(), 10, |effect| {
            if output.is_some() { return Err(invalid()); }
            let count = coordinates.completed_coordinate_count(sources, effect)?;
            *output = Some(Self {
                source: OriginalNumericSourcesBinding::borrow(sources, effect)?,
                cursor: ArrayPointExclusionCursor::new(count).map_err(ValueError::invariant)?,
                pending: None, complete: false, refused: false, closing: false,
            });
            Ok(())
        })
    }

    /// 📏 Quotes the bounded scanner state and one interval sweep transition.
    pub fn scan_demand() -> RetirementDemand {
        fixed(size_of::<ArrayPointExclusionCursor>() + size_of::<Option<OverlapStorage>>() + 2 * size_of::<bool>() + ArrayOverlapSweep::transition_copy_bound())
    }

    /// ⏱ Quotes the unchanged source checks and one capped scan body.
    pub fn scan_work(body: usize) -> u64 { 8 + body.min(4096) as u64 }

    /// ⏭ Advances the array scan, returning any exact storage request separately.
    pub fn scan<M: NumericCoordinateSource>(&mut self, sources: &NumericWorksheetSources<'_, M>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        if self.complete { return RetainedWorkOutcome { result: Ok(Some(Default::default())), work: 0 }; }
        let demand = Self::scan_demand();
        paid(effect, demand, Self::scan_work(body), |effect| {
            self.source.verify(sources, effect)?;
            if self.pending.is_some() || self.closing || self.refused || !(2..=4096).contains(&body) { return Err(invalid()); }
            let status = match self.cursor.advance(sources.root.get(), |index| sources.mutation.get().numeric_coordinate(index), body) {
                Ok((_, status)) => status,
                Err(error) => {
                    self.refused = true;
                    return Err(ValueError::invariant(error).with_retained_progress(progress(demand)));
                }
            };
            match status {
                ArrayGroupStatus::NeedStorage(demand) => self.pending = Some(demand),
                ArrayGroupStatus::Complete => self.complete = true,
                _ => {}
            }
            Ok(())
        })
    }

    /// 🚦 Reports that Work can move to the separately admitted backing change.
    pub fn needs_growth(&self) -> bool { self.pending.is_some() }

    /// ✅ Reports completed original array exclusion before releasing backing.
    pub fn is_complete(&self) -> bool { self.complete }

    /// 📏 Quotes receiving or retiring the fixed backing-change handle.
    pub fn growth_handle_demand() -> RetirementDemand {
        fixed(size_of::<Option<OverlapGrowth>>() + size_of::<Option<OverlapStorage>>())
    }

    /// 🧱 Starts the actual backing replacement for this cursor's pending request.
    pub fn receive_growth<M>(&self, sources: &NumericWorksheetSources<'_, M>, output: &mut Option<OverlapGrowth>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        paid(effect, Self::growth_handle_demand(), 6, |effect| {
            self.source.verify(sources, effect)?;
            if output.is_some() || self.closing { return Err(invalid()); }
            *output = Some(self.cursor.select_growth(self.pending.ok_or_else(invalid)?)?);
            Ok(())
        })
    }

    /// 📏 Quotes the next allocation, copy, or release for the exact pending request.
    pub fn growth_demand(&self, growth: &OverlapGrowth) -> Result<RetirementDemand, ValueError> {
        if self.pending != Some(growth.kind()) || self.closing { return Err(invalid()); }
        self.cursor.growth_demand(growth)
    }

    /// 🔄 Performs one backing replacement step against the same issued numeric source.
    pub fn advance_growth<M>(&mut self, sources: &NumericWorksheetSources<'_, M>, growth: &mut OverlapGrowth, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, ValueError> {
        let before = effect.performed_work();
        let result = (|| {
            if effect.remaining_work_units()? < 6 || !effect.performed(6)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            self.source.verify(sources, effect)?;
            self.growth_demand(growth)?;
            self.cursor.advance_growth(growth, effect).result
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 📦 Returns the finished backing handle and permits the same original scan to continue.
    pub fn finish_growth<M>(&mut self, sources: &NumericWorksheetSources<'_, M>, growth: &mut Option<OverlapGrowth>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        paid(effect, Self::growth_handle_demand(), 6, |effect| {
            self.source.verify(sources, effect)?;
            if !growth.as_ref().is_some_and(|job| self.pending == Some(job.kind()) && job.is_complete()) { return Err(invalid()); }
            *growth = None;
            self.pending = None;
            Ok(())
        })
    }

    /// 📉 Quotes the actual retained scan allocation before normal or cancelled retirement.
    pub fn release_demand(&self) -> RetirementDemand {
        let demand = self.cursor.release_demand();
        RetirementDemand { copy_bytes: demand.copy_bytes + size_of::<bool>(), ..demand }
    }

    /// ♻️ Returns one paid allocation and blocks subsequent scanning on the retired cursor.
    pub fn release(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        let demand = self.release_demand();
        if demand.release_bytes == 0 { return RetainedWorkOutcome { result: Ok(Some(Default::default())), work: 0 }; }
        let retired = paid(effect, demand, 1, |effect| {
            self.source.verify_issuer(effect)?;
            self.closing = true;
            if self.cursor.release_storage(demand.release_bytes) != demand.release_bytes { return Err(invalid()); }
            Ok(())
        });
        RetainedWorkOutcome {
            result: retired.result.map(|step| step.map(|mut progress| {
                progress.released_bytes = demand.release_bytes;
                progress
            })),
            work: retired.work,
        }
    }

    /// 📏 Quotes lending the finished statement of array exclusion.
    pub fn proof_demand() -> RetirementDemand { fixed(size_of::<Option<OriginalArrayExclusionProof>>()) }

    /// 🛡️ Issues the proof only after original validation and complete backing release.
    pub fn proof<M>(&self, sources: &NumericWorksheetSources<'_, M>, output: &mut Option<OriginalArrayExclusionProof>, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
        paid(effect, Self::proof_demand(), 6, |effect| {
            self.source.verify(sources, effect)?;
            if !self.complete || self.pending.is_some() || self.release_demand().release_bytes != 0 || output.is_some() { return Err(invalid()); }
            *output = Some(OriginalArrayExclusionProof { source: self.source });
            Ok(())
        })
    }
}

impl Drop for OriginalArrayExclusion {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.release_demand().release_bytes == 0, "original numeric array scan needs paid retirement");
    }
}

fn invalid() -> ValueError { ValueError::invariant("original numeric array exclusion is unavailable") }
