//! 📸️ The original Store read belongs to evaluation work until its consumers close.

use semio_framework_job::{close_original_source_effect_step, InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{OriginalRetirementFailure, RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, RetireOwned, ValueError};
use semio_framework_value::retained_clone::{retained_clone_grant_admits, RetainedCloneClose, RetainedCloneSource, RetainedCloneSourceAdmission};
use semio_os_kernel::os_store::snapshot_read::{SnapshotRead, SnapshotReadSourceStaging};
use semio_plugin::retained_command::ArtifactCommandSnapshotRead;
use std::mem::{ManuallyDrop, size_of};

type Source<P> = RetainedCloneSource<P, SnapshotRead<P>>;
type Admission<P> = RetainedCloneSourceAdmission<P, SnapshotRead<P>>;

/// 🪪️ Moves and seals the actual issuer read donated to the original hosted command.
pub struct NormEvaluationRead<P: RetireOwned + Sync> {
    captured: ManuallyDrop<Option<SnapshotRead<P>>>,
    staging: ManuallyDrop<SnapshotReadSourceStaging<P>>,
    sealed: ManuallyDrop<Option<Source<P>>>,
    retirement: RetainedCloneClose,
    closing: bool,
}

impl<P: RetireOwned + Sync> Default for NormEvaluationRead<P> {
    fn default() -> Self {
        Self {
            captured: ManuallyDrop::new(None),
            staging: ManuallyDrop::new(Default::default()),
            sealed: ManuallyDrop::new(None),
            retirement: Default::default(),
            closing: false,
        }
    }
}

fn invalid() -> ValueError {
    ValueError::invariant("evaluation Store read does not match the original committed source")
}

impl<P: RetireOwned + Sync> NormEvaluationRead<P> {
    fn stage_birth_demand() -> RetirementDemand {
        RetirementDemand {
            copy_bytes: size_of::<Option<Admission<P>>>() + size_of::<Option<SnapshotRead<P>>>(),
            depth: 1,
            ..Default::default()
        }
    }

    /// 📏️ Quotes the exact next movement, projection, or published source check.
    pub fn work_demand(&self) -> Result<RetirementDemand, ValueError> {
        if !self.staging.terminal_is_empty() {
            return self.staging.next_demand();
        }
        Ok(if self.sealed.is_some() {
            RetirementDemand { depth: 1, ..Default::default() }
        } else if self.captured.is_some() {
            Self::stage_birth_demand()
        } else {
            ArtifactCommandSnapshotRead::<P>::take_demand()
        })
    }

    /// 📥️ Advances at most one granted movement or projection of the original Store issuer.
    pub fn advance(&mut self, input: &ArtifactCommandSnapshotRead<'_, P>, snapshot: &P, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let operation = input.operation;
        if self.closing || !input.source.is_some_and(|source| source.matches(cx))
            || operation.generation != cx.generation().0
            || operation.operation_id != cx.operation().0 {
            return Err(invalid().into());
        }
        if cx.should_yield() || cx.is_cancelled() {
            return Ok(false);
        }
        let revision = operation.canonical_base_revision;
        let generation = operation.generation;
        if self.sealed.is_some() && self.staging.terminal_is_empty() {
            return self.source(generation, revision).map(|_| true).map_err(Into::into);
        }
        if let Some(read) = self.captured.as_ref().or_else(|| self.staging.original_authority()) {
            if !read.commit_authority_matches(generation, revision) || !read.try_get().is_some_and(|root| std::ptr::eq(root, snapshot)) {
                return Err(invalid().into());
            }
        }
        if self.staging.terminal_is_empty() {
            if self.captured.is_none() {
                input.validate_current(snapshot, cx)?;
                *self.captured = input.take_current(generation, revision, cx)?;
            } else {
                let demand = Self::stage_birth_demand();
                if cx.retained_work_can_enter(demand) {
                    cx.consume_fuel(1);
                    cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() })?;
                    let captured = self.captured.take().ok_or_else(invalid)?;
                    if let Err((error, captured)) = self.staging.begin(captured) {
                        *self.captured = Some(captured);
                        return Err(error.into());
                    }
                }
            }
            return Ok(false);
        }
        let demand = self.staging.next_demand()?;
        if !cx.retained_work_can_enter(demand) {
            return Ok(false);
        }
        let grant = cx.retained_grant();
        let Some((turn, work)) = cx.with_original_source_effect(grant, |_, effect| self.staging.step(&mut self.sealed, effect))? else {
            return Ok(false);
        };
        cx.consume_fuel(u64::try_from(work).map_err(|_| invalid())?);
        match turn.result {
            Ok(step) => cx.consume_retained(step.progress())?,
            Err(error) => return Err(OriginalTurnFailure::debit_original(error, cx)),
        }
        Ok(false)
    }

    /// 🔐️ Lends the published source after checking the exact immutable Store anchor.
    pub fn source(&self, generation: u64, revision: [u8; 32]) -> Result<&Source<P>, ValueError> {
        if self.closing { return Err(invalid()); }
        let source = self.recovery_source()?;
        if !source.original_authority().is_some_and(|read| read.commit_authority_matches(generation, revision)) { return Err(invalid()); }
        Ok(source)
    }

    /// ↩️ Lends the same physical owner to recover an outstanding decoder action after cancellation.
    pub fn recovery_source(&self) -> Result<&Source<P>, ValueError> {
        self.sealed.as_ref().filter(|source| self.staging.terminal_is_empty() && !source.publication_pending()).ok_or_else(invalid)
    }

    /// 📏️ Quotes the same staged cancellation or retained owner selected for close.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.staging.terminal_is_empty() {
            return self.staging.close_demand();
        }
        if !self.retirement.is_empty() {
            return self.retirement.demands(body);
        }
        if let Some(source) = self.sealed.as_ref() {
            return if source.terminal_is_empty() { Ok(Self::clear_demand()) } else { source.next_close_demand(body) };
        }
        self.retirement.next_owner_demands::<SnapshotRead<P>>(self.captured.is_some(), &None, body)
    }

    /// ♻️ Returns the captured lease under the original job after all downstream borrowers close.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        self.closing = true;
        if self.terminal_is_empty() {
            return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() });
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        if self.staging.terminal_is_empty() {
            let source_active = self.sealed.as_ref().is_some_and(|source| !source.terminal_is_empty());
            let birth = if source_active { self.sealed.as_ref().is_some_and(|source| source.requires_original_birth()) } else { self.retirement.requires_original_birth() };
            let original = if source_active { self.sealed.as_ref().is_some_and(|source| source.requires_original_control()) } else { self.retirement.requires_original_control() };
            if birth || original {
                let grant = cx.retained_grant();
                let work = if source_active { self.sealed.as_ref().unwrap().next_close_work_demand(body)? } else { self.retirement.next_owner_work::<SnapshotRead<P>>(false, &None, body)? }.max(1);
                let progress = cx.recover_native_receiving(demand, |native| {
                    if birth {
                        return match native.with_original_close(|loan| Ok::<_, ValueError>(if source_active { self.sealed.as_mut().unwrap().close_original_birth_step(loan, grant) } else { self.retirement.step_original_birth(loan, grant) })) {
                            Ok(poll) => close_original_receipt(poll, 0),
                            Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
                        };
                    }
                    match native.with_original_effect_retirement_reported(demand, work, |native, effect| {
                        match native.with_original_close(|loan| Ok::<_, ValueError>(if source_active { self.sealed.as_mut().unwrap().close_original_step(loan, body, effect) } else { self.retirement.step_original(loan, body, effect) })) {
                            Ok(poll) => poll,
                            Err(error) => RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }),
                        }
                    }) {
                        Ok(Some((poll, spent))) => close_original_receipt(poll, spent),
                        Ok(None) => RetainedWorkOutcome { result: Ok(Default::default()), work: 0 },
                        Err(error) => RetainedWorkOutcome { result: Err(error.into()), work: 0 },
                    }
                })?;
                return Ok(InteractiveJobCloseStep::Pending { progress });
            }
        }
        close_original_source_effect_step(cx, demand, |effect| -> RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure> {
            if !self.staging.terminal_is_empty() {
                let turn = self.staging.close_step(&mut self.captured, &mut self.sealed, effect);
                return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: turn.result.map_err(Into::into), work: turn.work });
            }
            if let Some(source) = self.sealed.as_mut() {
                if source.terminal_is_empty() {
                    return RetainedWorkPoll::Complete(self.clear_source(effect));
                }
                return source.close_step(body, effect);
            }
            if !self.retirement.is_empty() {
                return self.retirement.step_granted(body, effect);
            }
            let turn = self.retirement.begin_granted(&mut self.captured, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome {
                result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Progress(Default::default()))).map_err(Into::into),
                work: turn.work,
            })
        })
    }

    fn clear_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<Source<P>>>(), depth: 1, ..Default::default() }
    }

    fn clear_source(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneStep, OriginalRetirementFailure> {
        let demand = Self::clear_demand();
        let before = effect.performed_work();
        let result = (|| {
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < 1 || !effect.performed(1)? {
                return Ok(RetainedCloneStep::Progress(Default::default()));
            }
            *self.sealed = None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    /// 🧹️ Checks that no Store lease, staged projection or close ticket remains.
    pub fn terminal_is_empty(&self) -> bool {
        self.captured.is_none() && self.staging.terminal_is_empty()
            && self.sealed.is_none() && self.retirement.is_empty()
    }
}

fn close_original_receipt(poll: RetainedWorkPoll<RetainedCloneStep, OriginalRetirementFailure>, spent: u128) -> RetainedWorkOutcome<RetainedCloneProgress, OriginalRetirementFailure> {
    match poll {
        RetainedWorkPoll::Complete(turn) => RetainedWorkOutcome { result: turn.result.map(|step| step.progress()), work: turn.work.max(spent) },
        RetainedWorkPoll::Pending { work } => RetainedWorkOutcome { result: Ok(Default::default()), work: work.max(spent) },
    }
}

impl<P: RetireOwned + Sync> Drop for NormEvaluationRead<P> {
    fn drop(&mut self) {
        assert!(self.terminal_is_empty() || std::thread::panicking(), "evaluation must close its original Store read");
    }
}
