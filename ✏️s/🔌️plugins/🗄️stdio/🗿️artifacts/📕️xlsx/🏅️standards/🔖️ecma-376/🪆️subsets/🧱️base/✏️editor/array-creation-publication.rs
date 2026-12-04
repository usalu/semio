//! 📬 Owns the proved creation mutation and its Store publication pages.

use semio_framework_value::{ErasedSnapshotRetirement, RetirementDemand, RetainedWorkOutcome, RetainedWorkPoll, ValueError};
use semio_os_kernel::os_store::snapshot_read::{
    artifact_retirement_admit_owned, artifact_retirement_admit_shared_lease,
    artifact_retirement_box_close_step, artifact_retirement_box_demands,
    artifact_retirement_owned_birth_demands, artifact_retirement_shared_lease_birth_demands,
};
use semio_plugin::{Emit, retained_command::__job::{OriginalTurnFailure, StepContext, close_original_source_effect_step}};
use semio_s_artifact_stdio_xlsx_base_commands::{
    array_preview::NumericPreview,
    retained_source::{
        OriginalWorksheetRead, array_creation_transfer::ArrayCreationTransfer,
        array_publication::ArrayMutationPublication, insertion_revision::InsertionRevisionOutput,
    },
};
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::snapshot::XlsxSnapshot;
use semio_s_artifact_stdio_xlsx_base_mutations::standards::v_ecma_376::subsets::base::schema::mutations::XlsxMutation;
use std::sync::Arc;

/// 🗂 Holds creation proof, the original mutation and workbook alias through paid authoring.
#[derive(Default)]
pub struct ArrayCreationPublication {
    proof: Option<ArrayCreationTransfer>,
    mutation: Option<XlsxMutation>,
    alias: Option<Arc<XlsxSnapshot>>,
    pages: ArrayMutationPublication,
    retirement: Option<Box<dyn ErasedSnapshotRetirement>>,
}

impl ArrayCreationPublication {
    /// 🔐 Captures the authenticated revision while the original formula belongs to its XML node.
    pub fn capture(
        &mut self,
        numeric: &NumericPreview,
        proof: &InsertionRevisionOutput,
        generation: u64,
        revision: [u8; 32],
        owner: &Arc<XlsxSnapshot>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        numeric.witness_array_creation(proof, generation, revision, owner, &mut self.proof, cx)
    }

    /// 📍 Reports whether the revision witness reached this publication owner.
    pub fn has_proof(&self) -> bool { self.proof.is_some() }

    /// 🔎 Borrows the pending original creation and its exact workbook alias.
    pub fn pending_creation(&self) -> Option<(&XlsxMutation, &Arc<XlsxSnapshot>)> {
        Some((self.mutation.as_ref()?, self.alias.as_ref()?))
    }

    /// 🧮 Reports the Store work footprint of the staged creation.
    pub fn declared_rows(&self) -> usize { self.pages.declared_rows() }

    /// 📏 Quotes creation transfer, page allocation, append or the final emission.
    pub fn demand(&self, limit: usize) -> Result<RetirementDemand, ValueError> {
        self.check_limit(limit)?;
        if self.pages.is_complete() { return Ok(ArrayMutationPublication::finish_demand()); }
        if self.pages.declared_rows() != 0 { return self.pages.append_demand(); }
        if self.mutation.is_none() {
            if self.proof.is_none() { return Err(ValueError::invariant("array creation publication needs its original proof")); }
            Ok(ArrayCreationTransfer::finish_demand())
        } else if self.pages.terminal_is_empty() {
            ArrayMutationPublication::birth_demand(limit)
        } else {
            self.pages.append_demand()
        }
    }

    /// ⏭ Performs one paid creation transfer, page allocation or append.
    pub fn advance(&mut self, numeric: &mut NumericPreview, read: &OriginalWorksheetRead, limit: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.check_limit(limit)?;
        if self.pages.declared_rows() != 0 { return Ok(true); }
        if self.mutation.is_none() {
            let proof = self.proof.as_mut().ok_or_else(|| ValueError::invariant("array creation publication needs its original proof"))?;
            numeric.take_creation_mutation(proof, read, &mut self.mutation, &mut self.alias, cx)?;
        } else if self.pages.terminal_is_empty() {
            self.pages.begin(read, limit, cx)?;
        } else {
            return self.pages.append(read, &mut self.mutation, cx);
        }
        Ok(false)
    }

    /// ✅ Reports whether the creation and all planned recalculation mutations are staged.
    pub fn is_complete(&self) -> bool { self.pages.is_complete() }

    /// ➕ Moves the next already-authored recalculation mutation into its paid Store page.
    pub fn append_recalculation(
        &mut self,
        read: &OriginalWorksheetRead,
        mutation: &mut Option<XlsxMutation>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        if self.pages.declared_rows() == 0 || self.pages.is_complete() {
            return Err(ValueError::invariant("array recalculation requires a staged creation and an open page plan").into());
        }
        self.pages.append(read, mutation, cx)
    }

    fn check_limit(&self, limit: usize) -> Result<(), ValueError> {
        if self.pages.mutation_limit().is_some_and(|count| count != limit) {
            return Err(ValueError::invariant("array gesture changed its original mutation limit"));
        }
        ArrayMutationPublication::birth_demand(limit)?;
        Ok(())
    }

    /// 🔏 Quotes the paid completion of the authored array gesture.
    pub fn seal_demand() -> RetirementDemand { ArrayMutationPublication::seal_demand() }

    /// 🧾 Closes the complete ordered sequence under the original Store issuer.
    pub fn seal(&mut self, read: &OriginalWorksheetRead, count: usize, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.pages.seal(read, count, cx)
    }

    /// 📤 Transfers the staged creation into the framework's artifact mutation emission.
    pub fn finish(&mut self, read: &OriginalWorksheetRead, output: &mut Option<Emit<XlsxMutation>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        self.pages.finish(read, output, cx)
    }

    /// ✅ Reports that all temporary original owners have been returned.
    pub fn is_retired(&self) -> bool {
        self.pages.terminal_is_empty() && self.mutation.is_none() && self.alias.is_none() && self.retirement.is_none()
    }

    /// 📉 Quotes the next owned page, mutation or shared-alias retirement.
    pub fn close_demand(&self, copy: usize) -> Result<RetirementDemand, ValueError> {
        if !self.pages.terminal_is_empty() {
            self.pages.close_demand(copy)
        } else if let Some(retirement) = self.retirement.as_ref() {
            artifact_retirement_box_demands(retirement, copy)
        } else if self.mutation.is_some() {
            artifact_retirement_owned_birth_demands(&self.mutation)
        } else if self.alias.is_some() {
            artifact_retirement_shared_lease_birth_demands(&self.alias)
        } else {
            Ok(RetirementDemand::default())
        }
    }

    /// ♻️ Returns any untransferred mutation pages, mutation or workbook alias in bounded turns.
    pub fn close(&mut self, read: &OriginalWorksheetRead, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        if !cx.original_retirement_active() || !read.matches_turn(cx) {
            return Err(ValueError::invariant("array creation publication requires original retirement").into());
        }
        if self.is_retired() { return Ok(true); }
        if !self.pages.terminal_is_empty() {
            self.pages.close_step(read, cx)?;
            return Ok(false);
        }
        let copy = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(copy)?;
        close_original_source_effect_step(cx, demand, |effect| {
            if self.retirement.is_some() {
                return artifact_retirement_box_close_step(&mut self.retirement, copy, effect);
            }
            let turn = if self.mutation.is_some() {
                artifact_retirement_admit_owned(&mut self.mutation, &mut self.retirement, effect)
            } else {
                artifact_retirement_admit_shared_lease(&mut self.alias, &mut self.retirement, effect)
            };
            RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work })
        })?;
        Ok(false)
    }
}
