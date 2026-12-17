//! 📝 Fixed admission and progress accounting for original numeric patch proofs.

use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};

pub(super) fn fixed(bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() } }
pub(super) type Identity = (u64, usize, usize, usize);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct OriginalNumericSourcesBinding {
    issuer: semio_framework_value::retained_clone::OriginalSourceTurnIssuerIdentity,
    mutation: Identity,
    snapshot: Identity,
    root: Identity,
}

impl OriginalNumericSourcesBinding {
    pub(super) fn borrow<M>(sources: &crate::coordinate::NumericWorksheetSources<'_, M>, effect: &RetainedAllocationEffect<'_>) -> Result<Self, ValueError> {
        Ok(Self {
            issuer: effect.work_source_turn().ok_or_else(|| ValueError::invariant("numeric worksheet work requires original Source"))?.issuer(),
            mutation: sources.mutation.reference_identity(),
            snapshot: sources.snapshot.reference_identity(),
            root: sources.root.reference_identity(),
        })
    }

    pub(super) fn verify_issuer(&self, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if effect.work_source_turn().map(|turn| turn.issuer()) != Some(self.issuer) {
            return Err(ValueError::invariant("numeric worksheet Work issuer changed"));
        }
        Ok(())
    }

    pub(super) fn verify<M>(&self, sources: &crate::coordinate::NumericWorksheetSources<'_, M>, effect: &RetainedAllocationEffect<'_>) -> Result<(), ValueError> {
        if *self != Self::borrow(sources, effect)? { return Err(ValueError::invariant("numeric worksheet original sources changed")); }
        Ok(())
    }
}


pub(super) fn progress(demand: RetirementDemand) -> RetainedCloneProgress {
    RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }
}

pub(super) fn paid(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64, step: impl FnOnce(&RetainedAllocationEffect<'_>) -> Result<(), ValueError>) -> RetainedWorkOutcome<Option<RetainedCloneProgress>> {
    let before = effect.performed_work();
    let result = (|| {
        if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < work || !effect.performed(work)? {
            return Ok(None);
        }
        step(effect)?;
        Ok(Some(progress(demand)))
    })();
    RetainedWorkOutcome { result, work: effect.performed_work() - before }
}
