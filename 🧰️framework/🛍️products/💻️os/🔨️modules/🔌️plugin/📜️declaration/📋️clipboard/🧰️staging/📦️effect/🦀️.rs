//! 📋️ Original, grant-funded construction of a single clipboard effect vector.
use std::marker::PhantomData;
use semio_framework::kernel::{ClipboardFragment,Effect};
use semio_framework_job::{InteractiveJobCloseStep,OriginalConstructionAdmission,OriginalConstructionDemand,OriginalConstructionStatus,OriginalTurnFailure,StepContext,admit_original_construction_resumable_step,close_original_effect_step};
use semio_framework_value::{RetainedCloneProgress,RetainedCloneStep,RetainedWorkOutcome,RetainedWorkPoll,RetirementDemand,ValueError,ValueRefusalKind,retained_clone::RetainedCloneClose};
use semio_plugin_decl_app::{ArtifactApp,app_emission::EphemeralEmit};
use semio_plugin_decl_emission::Emit;

/// 📦️ Keeps a one-effect backing in its original stage until the pending emission takes it.
pub struct ClipboardEffectStage<A: ArtifactApp> {
    effects: Option<Vec<Effect>>,
    admission: OriginalConstructionAdmission,
    retirement: RetainedCloneClose,
    taken: bool,
    closing: bool,
    app: PhantomData<fn() -> A>,
}
impl<A: ArtifactApp> Default for ClipboardEffectStage<A> {
    fn default() -> Self { Self { effects: None, admission: Default::default(), retirement: Default::default(), taken: false, closing: false, app: PhantomData } }
}
impl<A: ArtifactApp> ClipboardEffectStage<A> {
    /// 📏️ Quotes the fixed vector header and one effect backing.
    pub fn construction_demand() -> OriginalConstructionDemand {
        OriginalConstructionDemand { items: 1, copy_bytes: std::mem::size_of::<Vec<Effect>>(), capacity_bytes: std::mem::size_of::<Effect>(), release_bytes: 0, depth: 1 }
    }
    fn drive(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let status = admit_original_construction_resumable_step(cx, &mut self.effects, &mut self.admission, Self::construction_demand(), 1, |_, actual| {
            let mut effects = Vec::<Effect>::new();
            let result = effects.try_reserve_exact(1).map_err(|_| ValueError::literal(ValueRefusalKind::AllocationFailed, "clipboard effect backing refused")).and_then(|()| {
                let bytes = effects.capacity().checked_mul(std::mem::size_of::<Effect>()).ok_or_else(|| ValueError::literal(ValueRefusalKind::OwnershipLimit, "clipboard effect backing extent overflow"))?;
                *actual = Some(bytes);
                Ok((effects, RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Vec<Effect>>(), retained_capacity_bytes: bytes, ..Default::default() }))
            });
            RetainedWorkOutcome { result, work: 1 }
        })?;
        match status { OriginalConstructionStatus::Ready => Ok(true), OriginalConstructionStatus::Pending => Ok(false), OriginalConstructionStatus::Failed => Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "clipboard effect construction failed; causes remain retained").into()) }
    }
    /// 🎟️ Advances the original vector allocation until its receipt is settled.
    pub fn advance(&mut self, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.taken || self.closing { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "clipboard effect stage is closed").into()); }
        self.drive(cx)
    }
    /// 📤️ Moves the original fragment and vector into an empty pending emission under a paid header transfer.
    pub fn transfer_step(&mut self, fragment: &mut Option<ClipboardFragment>, pending: &mut Option<(semio_plugin_decl_emission::ArtifactMutationOutcome<A::Mutation,A::ConfigMutation,A::DraftMutation>,EphemeralEmit<A>)>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if pending.is_some() || fragment.is_none() { return Err(ValueError::literal(ValueRefusalKind::InvariantViolated, "clipboard effect source or destination is invalid").into()); }
        if cx.is_cancelled() || !self.advance(cx)? { return Ok(false); }
        let bytes = std::mem::size_of_val(fragment) + std::mem::size_of_val(pending) + std::mem::size_of::<Effect>() + std::mem::size_of::<bool>();
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
        cx.consume_retained(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        let mut effects = self.effects.take().expect("settled clipboard effect backing");
        effects.push(Effect::ClipboardWrite { fragment: fragment.take().expect("original clipboard fragment") });
        let mut emit = Emit::default();
        emit.effects = effects;
        *pending = Some((Ok(emit), EphemeralEmit::default()));
        self.taken = true;
        Ok(true)
    }
    /// ♻️ Requests paid cancellation of the staged vector and original construction.
    pub fn begin_close(&mut self) { self.closing = true; }
    /// 📏️ Quotes the next owned close frontier.
    pub fn close_demand(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if !self.admission.terminal_is_empty() { return Ok(self.admission.close_demand()); }
        self.retirement.next_owner_demands::<Vec<Effect>>(self.effects.is_some(), &None, body)
    }
    /// 🧹️ Retires one admitted frontier while keeping the original vector in custody.
    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        if self.admission.pending_recovery().is_some() {
            let before = cx.retained_progress();
            self.drive(cx)?;
            let after = cx.retained_progress();
            return Ok(InteractiveJobCloseStep::Pending { progress: RetainedCloneProgress { copied_items: after.copied_items - before.copied_items, copied_bytes: after.copied_bytes - before.copied_bytes, retained_capacity_bytes: after.retained_capacity_bytes - before.retained_capacity_bytes, released_bytes: after.released_bytes - before.released_bytes } });
        }
        if !self.admission.terminal_is_empty() { let step = self.admission.retire_step(cx)?; return Ok(if self.terminal_is_empty() { step } else { InteractiveJobCloseStep::Pending { progress: step.progress() } }); }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demand(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if self.retirement.is_empty() {
                let turn = self.retirement.begin_granted(&mut self.effects, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            } else { self.retirement.step_granted(body, effect) }
        })?;
        Ok(if self.terminal_is_empty() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step } })
    }
    /// ✅️ No vector or construction receipt remains in this stage.
    pub fn terminal_is_empty(&self) -> bool { self.closing && self.effects.is_none() && self.admission.terminal_is_empty() && self.retirement.is_empty() }
}
impl<A: ArtifactApp> Drop for ClipboardEffectStage<A> {
    fn drop(&mut self) { assert!(std::thread::panicking() || self.effects.is_none() && self.admission.terminal_is_empty() && self.retirement.is_empty(), "clipboard effect stage requires original funded closure"); }
}
