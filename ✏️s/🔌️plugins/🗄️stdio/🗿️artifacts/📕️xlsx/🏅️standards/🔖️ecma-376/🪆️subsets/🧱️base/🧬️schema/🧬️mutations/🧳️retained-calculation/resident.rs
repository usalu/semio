//! 🪴 Admits the selected calculation preparation without enlarging unrelated XLSX owners.

use super::{RetainedCalculation, RetainedCalculationMutation};
use semio_framework_replication_retained::retained::{Done, Reply, RetainedMutationCloseContext, RetainedMutationDecision, RetainedMutationPreparation};
use semio_framework_value::{
    OriginalRetirementCloseLoan, OriginalRetirementPoll, RetainedAllocationEffect, RetainedCloneGrant,
    RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError,
    retained_clone::{OriginalSourceTurnIssuerIdentity, RetainedCloneRef, RetainedCursorRelease, retained_clone_grant_admits},
};
use semio_framework_value_native_cursor_backing::NativeProjectionBacking;
use semio_s_artifact_stdio_xlsx_base_model::standards::v_ecma_376::subsets::base::schema::{diff::XlsxDiff, snapshot::XlsxSnapshot};
use std::mem::size_of;

type Identity = (u64, usize, usize, usize);
type Draft<'a, M> = RetainedCloneRef<'a, M>;
type Source<'a> = RetainedCloneRef<'a, XlsxSnapshot>;
type Patch<'a> = RetainedCloneRef<'a, XlsxDiff>;
type Close<'a, M> = RetainedMutationCloseContext<'a, M>;

struct Binding {
    mutation: Identity,
    workbook: Identity,
    issuer: OriginalSourceTurnIssuerIdentity,
}

/// 📦 Holds only the paid backing and original binding until a calculation edit needs its owner.
pub struct ResidentCalculation<M: RetainedCalculationMutation> {
    backing: NativeProjectionBacking<RetainedCalculation<M>>,
    binding: Option<Binding>,
    closing: bool,
}

impl<M: RetainedCalculationMutation> ResidentCalculation<M> {
    fn check(&self, draft: Draft<'_, M>, source: Source<'_>) -> Result<(), ValueError> {
        if self.closing || self.binding.as_ref().is_some_and(|binding| {
            (binding.mutation, binding.workbook) != (draft.reference_identity(), source.reference_identity())
        }) { return Err(changed()); }
        Ok(())
    }

    fn issuer(&self, effect: &RetainedAllocationEffect<'_>) -> Result<OriginalSourceTurnIssuerIdentity, ValueError> {
        let issuer = effect.work_source_turn().ok_or_else(changed)?.issuer();
        if self.binding.as_ref().is_some_and(|binding| binding.issuer != issuer) { return Err(changed()); }
        Ok(issuer)
    }

    fn release_proof() -> RetainedCursorRelease<RetainedCalculation<M>> {
        unsafe { RetainedCursorRelease::native(RetainedCalculation::terminal_is_empty) }
    }
}

impl<M: RetainedCalculationMutation> RetainedMutationPreparation<XlsxSnapshot, M> for ResidentCalculation<M> {
    fn new() -> Self {
        Self { backing: NativeProjectionBacking::new_resident(RetainedCalculation::seed_template()), binding: None, closing: false }
    }

    fn birth_work() -> Result<u64, ValueError> { Ok(1) }

    fn decision_demand(&self, draft: Draft<'_, M>, source: Source<'_>, body: usize, work: u64) -> Result<RetirementDemand, ValueError> {
        self.check(draft, source)?;
        match self.backing.get() {
            Some(owner) => owner.decision_demand(draft, source, body, work),
            None if self.binding.is_none() => Ok(binding_demand()),
            None => self.backing.birth_demand(),
        }
    }

    fn decision_work_demand(&self, draft: Draft<'_, M>, source: Source<'_>, body: usize, work: u64) -> Result<u64, ValueError> {
        self.check(draft, source)?;
        match self.backing.get() {
            Some(owner) => owner.decision_work_demand(draft, source, body, work),
            None => Ok(u64::from(work != 0)),
        }
    }

    fn decision_item_demand(&self, draft: Draft<'_, M>, source: Source<'_>, body: usize, work: u64) -> Result<usize, ValueError> {
        self.check(draft, source)?;
        match self.backing.get() {
            Some(owner) => owner.decision_item_demand(draft, source, body, work),
            None => Ok(usize::from(work != 0)),
        }
    }

    fn decide_reply<'r>(&mut self, draft: Draft<'_, M>, source: Source<'_>, body: usize, work: u64,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool,
    ) -> Result<Done<'r>, ValueError> {
        self.check(draft, source)?;
        let issuer = self.issuer(effect)?;
        if let Some(owner) = self.backing.get_mut() {
            return owner.decide_reply(draft, source, body, work, effect, reply, recover);
        }
        if recover { return Err(changed()); }
        if work == 0 { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
        if self.binding.is_some() {
            return self.backing.birth_retirement_into(effect, reply.progress());
        }
        let demand = binding_demand();
        if !pay(effect, demand)? { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default())))); }
        self.binding = Some(Binding { mutation: draft.reference_identity(), workbook: source.reference_identity(), issuer });
        Ok(reply.complete(Ok(RetainedCloneStep::Progress(mark(demand)))))
    }

    fn take_decision(&mut self) -> RetainedMutationDecision<XlsxDiff> {
        self.backing.get_mut().expect("resident calculation decision").take_decision()
    }

    fn inverse_demand(&self, draft: Draft<'_, M>, source: Source<'_>, diff: Patch<'_>, body: usize, work: u64) -> Result<RetirementDemand, ValueError> {
        self.check(draft, source)?;
        self.backing.get().ok_or_else(changed)?.inverse_demand(draft, source, diff, body, work)
    }

    fn inverse_work_demand(&self, draft: Draft<'_, M>, source: Source<'_>, diff: Patch<'_>, body: usize, work: u64) -> Result<u64, ValueError> {
        self.check(draft, source)?;
        self.backing.get().ok_or_else(changed)?.inverse_work_demand(draft, source, diff, body, work)
    }

    fn inverse_item_demand(&self, draft: Draft<'_, M>, source: Source<'_>, diff: Patch<'_>, body: usize, work: u64) -> Result<usize, ValueError> {
        self.check(draft, source)?;
        self.backing.get().ok_or_else(changed)?.inverse_item_demand(draft, source, diff, body, work)
    }

    fn inverse_reply<'r>(&mut self, draft: Draft<'_, M>, source: Source<'_>, diff: Patch<'_>, body: usize, work: u64,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool,
    ) -> Result<Done<'r>, ValueError> {
        self.check(draft, source)?;
        self.issuer(effect)?;
        self.backing.get_mut().ok_or_else(changed)?.inverse_reply(draft, source, diff, body, work, effect, reply, recover)
    }

    fn take_inverse(&mut self) -> Vec<M> {
        self.backing.get_mut().expect("resident calculation inverse").take_inverse()
    }

    fn begin_close(&mut self) {
        if let Some(owner) = self.backing.get_mut() { owner.begin_close(); }
        self.closing = true;
    }

    fn close_started(&self) -> bool { self.closing }

    fn begin_close_demand(&self) -> RetirementDemand {
        if self.closing { return Default::default(); }
        self.backing.get().filter(|owner| !owner.close_started())
            .map_or_else(|| fixed(size_of::<bool>()), RetainedCalculation::begin_close_demand)
    }

    fn begin_close_work_demand(&self) -> u64 {
        if self.closing { return 0; }
        self.backing.get().filter(|owner| !owner.close_started()).map_or(1, RetainedCalculation::begin_close_work_demand)
    }

    fn begin_close_paid(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome<RetainedCloneProgress> {
        let before = effect.performed_work();
        let result = (|| {
            if self.closing { return Ok(Default::default()); }
            if self.binding.is_some() { self.issuer(effect)?; }
            let demand = self.begin_close_demand();
            if !retained_clone_grant_admits(effect.grant(), demand) || effect.remaining_work_units()? < self.begin_close_work_demand() {
                return Ok(Default::default());
            }
            if let Some(owner) = self.backing.get_mut().filter(|owner| !owner.close_started()) {
                let child = owner.begin_close_paid(effect);
                if child.work != effect.performed_work() - before { return Err(changed()); }
                return child.result;
            }
            if !effect.performed(1)? { return Ok(Default::default()); }
            self.closing = true;
            Ok(mark(demand))
        })();
        RetainedWorkOutcome { result, work: effect.performed_work() - before }
    }

    fn close_demand(&self, context: Close<'_, M>, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.closing { return Err(changed()); }
        if let Some(owner) = self.backing.get().filter(|owner| !owner.terminal_is_empty()) {
            return owner.close_demand(context, body);
        }
        if !self.backing.terminal_is_empty() { return self.backing.release_demand(Some(&Self::release_proof())); }
        Ok(if self.binding.is_some() { binding_demand() } else { Default::default() })
    }

    fn close_work_demand(&self, context: Close<'_, M>, body: usize) -> Result<u64, ValueError> {
        if !self.closing { return Err(changed()); }
        if let Some(owner) = self.backing.get().filter(|owner| !owner.terminal_is_empty()) {
            return owner.close_work_demand(context, body);
        }
        Ok(u64::from(!self.terminal_is_empty()))
    }

    fn requires_original_birth(&self) -> bool {
        self.closing && self.backing.get().is_some_and(RetainedCalculation::requires_original_birth)
    }

    fn requires_original_control(&self) -> bool {
        self.closing && self.backing.get().is_some_and(RetainedCalculation::requires_original_control)
    }

    fn close_original_birth_step(&mut self, original: &mut OriginalRetirementCloseLoan<'_>, grant: RetainedCloneGrant) -> OriginalRetirementPoll {
        if !self.requires_original_birth() {
            return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(changed().into()), work: 0 });
        }
        self.backing.get_mut().expect("resident calculation close owner").close_original_birth_step(original, grant)
    }

    fn close_reply<'r>(&mut self, context: Close<'_, M>, original: Option<&mut OriginalRetirementCloseLoan<'_>>, body: usize,
        effect: &mut RetainedAllocationEffect<'_>, reply: Reply<'r>, recover: bool,
    ) -> Result<Done<'r>, ValueError> {
        if !self.closing { return Err(changed()); }
        if self.binding.is_some() { self.issuer(effect)?; }
        if let Some(owner) = self.backing.get_mut().filter(|owner| !owner.terminal_is_empty()) {
            return owner.close_reply(context, original, body, effect, reply.progress(), recover);
        }
        if recover || original.is_some() { return Err(changed()); }
        if !self.backing.terminal_is_empty() {
            return self.backing.release_retirement_into(Some(Self::release_proof()), effect, reply.progress());
        }
        let mut progress = RetainedCloneProgress::default();
        if self.binding.is_some() {
            let demand = binding_demand();
            if !pay(effect, demand)? { return Ok(reply.complete(Ok(RetainedCloneStep::Progress(progress)))); }
            self.binding = None;
            progress = mark(demand);
        }
        Ok(reply.complete(Ok(RetainedCloneStep::Complete(progress))))
    }

    fn terminal_is_empty(&self) -> bool {
        self.closing && self.binding.is_none() && self.backing.terminal_is_empty()
    }
}

fn binding_demand() -> RetirementDemand { fixed(size_of::<Option<Binding>>()) }
fn fixed(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn mark(demand: RetirementDemand) -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() } }
fn pay(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand) -> Result<bool, ValueError> {
    Ok(retained_clone_grant_admits(effect.grant(), demand) && effect.remaining_work_units()? != 0 && effect.performed(1)?)
}
fn changed() -> ValueError { ValueError::invariant("resident calculation preparation changed its original authority") }
