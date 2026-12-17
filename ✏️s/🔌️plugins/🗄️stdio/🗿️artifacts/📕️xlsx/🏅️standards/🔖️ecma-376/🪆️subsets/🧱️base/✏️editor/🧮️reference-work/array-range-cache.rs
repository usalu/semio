//! 📚 Holds the original sources and authored cache for a retained array gesture.

use super::{array_anchor_revision::ArrayAnchorRevision, array_creation_publication::ArrayCreationPublication};
use semio_framework_value::{ErasedSnapshotRetirement, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError};
use semio_os_kernel::os_store::snapshot_read::{
    artifact_retirement_admit_owned, artifact_retirement_admit_shared_lease, artifact_retirement_box_close_step,
    artifact_retirement_box_demands, artifact_retirement_owned_birth_demands, artifact_retirement_shared_lease_birth_demands,
};
use semio_plugin::retained_command::__job::{close_original_source_effect_step, OriginalTurnFailure, StepContext};
use semio_s_artifact_stdio_xlsx_base_commands::{
    array_preview::NumericPreview,
    retained_source::{array_creation_transfer::ArrayCreationTransfer, insertion_revision::InsertionRevisionOutput, OriginalWorksheetRead},
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use semio_s_artifact_stdio_xlsx_base_range_cache::prepare::{RangeCachePreparation, RangePreparationStep};
use super::{
    cell_owned_revision::CellRevisionParentSlots,
    range_cache_authoring::{RangeCacheAuthoring, RangeCacheAuthoringStep},
    snapshot_alias::{clone_snapshot_alias, snapshot_alias_demand},
    stable_preview::StableNumericPreview,
    DestinationProof,
};
use std::sync::Arc;

/// 🚦 Reports the state of preparing or returning range-edit sources.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RangeArrayStep { Pending, Ready, GeneralRequired, CloseRequired }

/// 🧮 Owns the proved range inputs and joins cache authoring with creation publication.
#[derive(Default)]
pub struct RangeArrayCache {
    stable: Option<StableNumericPreview>,
    preparation: RangeCachePreparation,
    witness: Option<DestinationProof>,
    insertion: Option<InsertionRevisionOutput>,
    creation: Option<ArrayCreationTransfer>,
    alias: Option<Arc<XlsxSnapshot>>,
    authoring: RangeCacheAuthoring,
    authoring_started: bool,
    authored: bool,
    retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
    mutation: Option<XlsxMutation>,
}

impl RangeArrayCache {
    pub fn numeric(&self) -> Option<&NumericPreview> {
        self.stable.as_ref().and_then(StableNumericPreview::get)
    }

    pub fn numeric_mut(&mut self) -> Option<&mut NumericPreview> {
        self.stable.as_mut().and_then(StableNumericPreview::get_mut)
    }

    pub fn has_stable_preview(&self) -> bool { self.stable.is_some() }

    pub fn prepared(&self) -> bool { self.witness.is_some() }

    pub fn prepare_demand(&self) -> Result<RetirementDemand, ValueError> {
        if self.stable.is_none() { return Ok(StableNumericPreview::birth_demand()); }
        if self.preparation.destination_ready() { return Ok(RangeCachePreparation::destination_demand()); }
        self.preparation.demand()
    }

    pub fn prepare(&mut self, input: &mut Option<NumericPreview>, read: &OriginalWorksheetRead, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, cx: &mut StepContext<'_>) -> Result<RangeArrayStep, OriginalTurnFailure> {
        use RangeArrayStep as Step;
        let Some(preview) = self.stable.as_ref().and_then(StableNumericPreview::get) else {
            StableNumericPreview::receive(read, generation, revision, owner, input, &mut self.stable, cx)?;
            return Ok(Step::Pending);
        };
        if self.preparation.destination_ready() {
            self.preparation.take_destination(read, generation, revision, owner, preview, &mut self.witness, cx)?;
        } else if self.preparation.advance(read, generation, revision, owner, preview, cx)? == RangePreparationStep::GeneralRequired {
            return Ok(Step::GeneralRequired);
        }
        Ok(if self.prepared() { Step::Ready } else { Step::Pending })
    }

    pub fn author_demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if self.authored { return self.return_demand(copy, false); }
        if self.authoring_started { return self.authoring.demand(); }
        if self.insertion.is_none() { return Ok(ArrayAnchorRevision::proof_loan_demand()); }
        if self.alias.is_none() { return Ok(snapshot_alias_demand()); }
        if self.creation.is_none() { return Ok(ArrayCreationPublication::proof_transfer_demand()); }
        self.authoring.demand()
    }

    pub fn author(&mut self, insertion: &mut ArrayAnchorRevision, publication: &mut ArrayCreationPublication, generation: u64, revision: [u8; 32], owner: &Arc<XlsxSnapshot>, cx: &mut StepContext<'_>) -> Result<RangeArrayStep, OriginalTurnFailure> {
        use RangeArrayStep as Step;
        if self.authored {
            return Ok(if cx.with_original_retirement(|cx| self.return_children(insertion, publication, None, false, cx))? { Step::Ready } else { Step::Pending });
        }
        if !self.authoring_started {
            if self.insertion.is_none() {
                insertion.lend_proof(generation, revision, owner, &mut self.insertion, cx)?;
                return Ok(Step::Pending);
            }
            if self.alias.is_none() {
                clone_snapshot_alias(self.insertion.as_ref().unwrap(), generation, revision, owner, &mut self.alias, cx)?;
                return Ok(Step::Pending);
            }
            if self.creation.is_none() {
                let read = self.insertion.as_ref().unwrap().authenticated_read(generation, revision, owner, cx)?;
                publication.take_proof(read, &mut self.creation, cx)?;
                return Ok(Step::Pending);
            }
        }
        let certificate = self.preparation.certificate_mut().ok_or_else(|| ValueError::invariant("array range certificate missing"))?;
        let slots = CellRevisionParentSlots {
            proof: &mut self.insertion, witness: &mut self.witness, preview: &mut self.stable,
            creation: &mut self.creation, owner: &mut self.alias,
        };
        let result = self.authoring.advance(slots, generation, revision, certificate, &mut self.mutation, cx)?;
        self.authoring_started = !self.authoring.is_empty();
        Ok(match result {
            RangeCacheAuthoringStep::Pending => Step::Pending,
            RangeCacheAuthoringStep::GeneralRequired => Step::GeneralRequired,
            RangeCacheAuthoringStep::CloseRequired => Step::CloseRequired,
            RangeCacheAuthoringStep::Complete => { self.authored = true; Step::Pending }
        })
    }

    pub fn return_demand(&self, copy: usize, discard_mutation: bool) -> Result<RetirementDemand, ValueError> {
        if !self.authoring.is_empty() { return self.authoring.close_demand(); }
        if !self.preparation.is_empty() { return self.preparation.close_demand(); }
        if self.witness.is_some() { return Ok(DestinationProof::close_demand()); }
        if self.creation.is_some() { return Ok(ArrayCreationPublication::proof_transfer_demand()); }
        if let Some(retirement) = self.retirement.as_ref() { return artifact_retirement_box_demands(retirement, copy); }
        if self.alias.is_some() { return artifact_retirement_shared_lease_birth_demands(&self.alias); }
        if discard_mutation && self.mutation.is_some() { return artifact_retirement_owned_birth_demands(&self.mutation); }
        if self.insertion.is_some() { return Ok(ArrayAnchorRevision::proof_loan_demand()); }
        Ok(Default::default())
    }

    pub fn return_children(&mut self, insertion: &mut ArrayAnchorRevision, publication: &mut ArrayCreationPublication, read: Option<&OriginalWorksheetRead>, discard_mutation: bool, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if !self.authoring.is_empty() {
            let slots = CellRevisionParentSlots {
                proof: &mut self.insertion, witness: &mut self.witness, preview: &mut self.stable,
                creation: &mut self.creation, owner: &mut self.alias,
            };
            self.authoring.close(slots, cx)?;
        } else if !self.preparation.is_empty() || self.witness.is_some() || self.creation.is_some() {
            let read = match self.insertion.as_ref() {
                Some(insertion) => insertion.retirement_read(cx)?,
                None => read.ok_or_else(|| ValueError::invariant("array cache original worksheet missing"))?,
            };
            if !self.preparation.is_empty() { self.preparation.close(read, cx)?; }
            else if self.witness.is_some() { DestinationProof::close(&mut self.witness, read, cx)?; }
            else { publication.return_proof(read, &mut self.creation, cx)?; }
        } else if self.retirement.is_some() || self.alias.is_some() || discard_mutation && self.mutation.is_some() {
            let copy = cx.retained_grant().maximum_copy_bytes;
            let demand = self.return_demand(copy, discard_mutation)?;
            close_original_source_effect_step(cx, demand, |effect| {
                if self.retirement.is_some() { return artifact_retirement_box_close_step(&mut self.retirement, copy, effect); }
                let turn = if self.alias.is_some() {
                    artifact_retirement_admit_shared_lease(&mut self.alias, &mut self.retirement, effect)
                } else {
                    artifact_retirement_admit_owned(&mut self.mutation, &mut self.retirement, effect)
                };
                RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work })
            })?;
        } else if self.insertion.is_some() {
            insertion.return_proof(&mut self.insertion, cx)?;
        }
        Ok(self.children_returned(discard_mutation))
    }

    pub fn return_preview(&mut self, read: &OriginalWorksheetRead, numeric: &mut Option<NumericPreview>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        StableNumericPreview::handback(&mut self.stable, read, numeric, cx)
    }

    /// 📤 Transfers the cache row into the same publication as the array anchor.
    pub fn append(&mut self, publication: &mut ArrayCreationPublication, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        publication.append_recalculation(read, &mut self.mutation, cx)
    }

    pub fn children_returned(&self, discard_mutation: bool) -> bool {
        self.authoring.is_empty() && self.preparation.is_empty() && self.witness.is_none() && self.creation.is_none()
            && self.retirement.is_none() && self.alias.is_none() && self.insertion.is_none()
            && (!discard_mutation || self.mutation.is_none())
    }
}

pub fn preview_return_demand() -> RetirementDemand { StableNumericPreview::handback_demand() }
