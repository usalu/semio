//! 📤️ Retains a prepared clipboard effect until the original completion accepts it.
use semio_framework::kernel::ClipboardFragment;
use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext, close_original_effect_step};
use semio_framework_value::{RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, retained_clone::RetainedCloneClose};
use semio_plugin_decl_app::{ArtifactApp, app_emission::EphemeralEmit, tool_contract::ArtifactToolCompletion};
use semio_plugin_decl_emission::ArtifactMutationOutcome;
use semio_plugin_decl_clipboard_staging::ClipboardEffectStage;

type Pending<A> = (ArtifactMutationOutcome<<A as ArtifactApp>::Mutation, <A as ArtifactApp>::ConfigMutation, <A as ArtifactApp>::DraftMutation>, EphemeralEmit<A>);

/// 📦️ The original fragment stays caller-owned until the framework effect stage takes it.
pub struct ClipboardPublication<A: ArtifactApp> {
    stage: ClipboardEffectStage<A>,
    pending: Option<Pending<A>>,
    retirement: RetainedCloneClose,
    published: bool,
    closing: bool,
}

impl<A: ArtifactApp> Default for ClipboardPublication<A> {
    fn default() -> Self {
        Self { stage: ClipboardEffectStage::default(), pending: None, retirement: RetainedCloneClose::default(), published: false, closing: false }
    }
}

impl<A: ArtifactApp> ClipboardPublication<A> {
    pub fn stage(&mut self, fragment: &mut Option<ClipboardFragment>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        if self.pending.is_some() { return Ok(true); }
        self.stage.transfer_step(fragment, &mut self.pending, cx)
    }

    pub fn attach_cut(&mut self, mutations: &mut Option<Vec<A::Mutation>>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        let emit = self.pending.as_mut().and_then(|pending| pending.0.as_mut().ok())
            .ok_or_else(|| semio_framework_value::ValueError::invariant("clipboard cut emission is absent"))?;
        if !emit.artifact_mutations.is_empty() || mutations.is_none() {
            return Err(semio_framework_value::ValueError::invariant("clipboard cut mutation destination is invalid").into());
        }
        let bytes = std::mem::size_of::<Option<Vec<A::Mutation>>>() + std::mem::size_of::<Vec<A::Mutation>>();
        let grant = cx.retained_grant();
        if cx.should_yield() || cx.is_cancelled() || grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < bytes { return Ok(false); }
        cx.consume_retained(semio_framework_value::RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })?;
        cx.consume_fuel(1);
        emit.artifact_mutations = mutations.take().expect("clipboard cut mutations were checked");
        Ok(true)
    }

    pub fn publish(&mut self, completion: &ArtifactToolCompletion<A>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        completion.complete_emit_original(&mut self.pending, &mut self.published, cx)
    }

    pub fn begin_close(&mut self) {
        self.closing = true;
        self.stage.begin_close();
    }

    pub fn close_demands(&self, body: usize) -> Result<RetirementDemand, semio_framework_value::ValueError> {
        if !self.stage.terminal_is_empty() { return self.stage.close_demand(body); }
        self.retirement.next_owner_demands::<Pending<A>>(self.pending.is_some(), &None, body)
    }

    pub fn close_step(&mut self, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
        if !self.closing { return Ok(InteractiveJobCloseStep::Blocked); }
        if !self.stage.terminal_is_empty() {
            let step = self.stage.close_step(cx)?;
            return Ok(if self.terminal_is_empty() { step } else { match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step } });
        }
        let body = cx.retained_grant().maximum_copy_bytes;
        let demand = self.close_demands(body)?;
        let step = close_original_effect_step(cx, demand, |effect| {
            if self.retirement.is_empty() {
                let turn = self.retirement.begin_granted(&mut self.pending, effect);
                RetainedWorkPoll::Complete(RetainedWorkOutcome { work: turn.work, result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into) })
            } else {
                self.retirement.step_granted(body, effect)
            }
        })?;
        Ok(if self.terminal_is_empty() { step } else { match step { InteractiveJobCloseStep::Complete { progress } => InteractiveJobCloseStep::Pending { progress }, step => step } })
    }

    pub fn terminal_is_empty(&self) -> bool {
        self.closing && self.stage.terminal_is_empty() && self.pending.is_none() && self.retirement.is_empty()
    }
}

impl<A: ArtifactApp> Drop for ClipboardPublication<A> {
    fn drop(&mut self) {
        assert!(std::thread::panicking() || self.terminal_is_empty(), "clipboard publication requires funded retirement");
    }
}
