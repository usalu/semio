//! 📚 Drives the authenticated range-cache update through its original Store parents.

use super::{
    array_workbook_guard::{ArrayWorkbookGuard, ArrayWorkbookGuardStep},
    cell_owned_revision::CellRevisionParentSlots,
    cell_owned_work::OwnedCellRevisionWork,
    owned_range_cache_update::OwnedRangeCacheUpdate,
};
use semio_framework_value::{RetirementDemand, ValueError};
use semio_plugin::retained_command::__job::{OriginalTurnFailure, StepContext};
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use semio_s_artifact_stdio_xlsx_base_range_cache::RangeCacheCertificate;
use semio_s_artifact_stdio_xlsx_base_worksheet_source::revision::WorksheetRevisionStep;

/// 🚦 Reports the next action for one authenticated range update.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RangeCacheAuthoringStep { Pending, GeneralRequired, CloseRequired, Complete }

/// 📦 Composes formula discovery, original anchor revision and range update authoring.
#[derive(Default)]
pub struct RangeCacheAuthoring {
    workbook: ArrayWorkbookGuard,
    cell: OwnedCellRevisionWork,
    update: OwnedRangeCacheUpdate,
    authored: bool,
}

impl RangeCacheAuthoring {
    /// 📏 Quotes the next selected scan, revision, or mutation action.
    pub fn demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.authored { return self.close_demand(); }
        if self.workbook.certificate().is_none() { return self.workbook.demand(); }
        if self.cell.proof().is_none() { return self.cell.demand(); }
        self.update.demand()
    }

    /// ⏭ Performs one paid original-source action and returns all parents before reporting completion.
    pub fn advance(&mut self, slots: CellRevisionParentSlots<'_>, generation: u64, revision: [u8; 32], cache: &mut RangeCacheCertificate, output: &mut Option<XlsxMutation>, cx: &mut StepContext<'_>) -> Result<RangeCacheAuthoringStep, OriginalTurnFailure> {
        use RangeCacheAuthoringStep as Step;
        if cx.is_cancelled() { return Ok(Step::CloseRequired); }
        if self.authored {
            if output.is_none() { return Err(ValueError::invariant("authored range update left before original parents returned").into()); }
            return Ok(if cx.with_original_retirement(|cx| self.close(slots, cx))? { Step::Complete } else { Step::Pending });
        }
        let Some(absence) = self.workbook.certificate() else {
            let step = self.workbook.advance(slots.proof, slots.owner, generation, revision, cx)?;
            return Ok(if step == ArrayWorkbookGuardStep::FormulaPresent { Step::GeneralRequired } else { Step::Pending });
        };
        let Some(proof) = self.cell.proof() else {
            let step = self.cell.advance(slots, generation, revision, cx)?;
            return Ok(if step == WorksheetRevisionStep::CloseRequired { Step::CloseRequired } else { Step::Pending });
        };
        self.authored = self.update.advance(proof, absence, cache, output, cx)?;
        Ok(Step::Pending)
    }

    /// 📉 Quotes one reverse-order original parent return.
    pub fn close_demand(&self) -> Result<RetirementDemand, ValueError> {
        if !self.update.is_empty() { return Ok(self.update.close_demand()); }
        if !self.cell.is_empty() { return self.cell.close_demand(); }
        Ok(self.workbook.close_demand())
    }

    /// ♻️ Returns all partially used parents before the caller retires the cache or insertion.
    pub fn close(&mut self, slots: CellRevisionParentSlots<'_>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.update.is_empty() {
            let proof = self.cell.proof().ok_or_else(|| ValueError::invariant("range address original revision missing"))?;
            self.update.close(proof, cx)?;
        } else if !self.cell.is_empty() {
            self.cell.close(slots, cx)?;
        } else if !self.workbook.is_empty() {
            self.workbook.close(slots.proof, slots.owner, cx)?;
        }
        Ok(self.is_empty())
    }

    /// ✅ Reports complete return of the original parent owners.
    pub fn is_empty(&self) -> bool {
        self.workbook.is_empty() && self.cell.is_empty() && self.update.is_empty()
    }
}
