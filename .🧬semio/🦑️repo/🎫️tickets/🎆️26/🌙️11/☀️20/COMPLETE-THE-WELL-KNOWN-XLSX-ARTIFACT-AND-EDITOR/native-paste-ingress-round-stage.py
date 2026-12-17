from pathlib import Path
import hashlib
import json

t=Path(__file__).resolve().parent
o=t/"🗑️generated"/"paste-ingress-round"
o.mkdir(exist_ok=True)
s=(t/"native-paste-ingress-round.inc").read_text()
s=s.replace("fn quote(self: &Self)", "fn quote(&self)",1)
start=s.index("    /// 🔖 Borrows")
s=s[:start]+"""    /// 📏 Quotes release of the completed producer without consuming its handoff.
    pub fn authority_release_demand() -> RetirementDemand {
        RetirementDemand { copy_bytes: size_of::<Option<OriginalEffectAuthority<AdvanceProducer<A>>>>(), depth: 1, ..Default::default() }
    }

    /// ♻ Returns the selected producer after its original child and settlement are empty.
    pub fn release_authority(
        &mut self, context: &AdvanceContext<'_, A>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        check_context(context, cx)?;
        let Some(authority) = self.authority.as_ref() else { return Ok(true); };
        authority.producer().check(context)?;
        if authority.has_pending_action() || !self.child.terminal_is_empty() || !self.child.effect.has_no_retained_custody()
            || !self.success.terminal_is_empty() || !self.failure.terminal_is_empty()
        {
            return Ok(false);
        }
        let accepted = self.accepted.as_ref().is_some_and(|proof| recover::can_resume(cx, context, &self.child, authority, proof));
        let refused = self.refused.as_ref().is_some_and(|proof| proof.matches_context(cx, context));
        if !accepted && !refused && !(cx.original_retirement_active() && self.accepted.is_none() && self.refused.is_none()
            && context.status.is_none() && context.failure.is_none())
        {
            return Err(invalid().into());
        }
        paid(cx, Self::authority_release_demand(), |_, effect| {
            let result = if effect.performed(1)? {
                self.authority = None;
                RetainedCloneStep::Complete(RetainedCloneProgress {
                    copied_items: 1, copied_bytes: Self::authority_release_demand().copy_bytes, ..Default::default()
                })
            } else { RetainedCloneStep::Progress(Default::default()) };
            Ok(result)
        })
    }

    /// 🪢 Lets the paid phase transition consume an interim handoff or retain a terminal one.
    pub fn accepted_slot(&mut self) -> Result<&mut Option<AdvanceHandoff>, ValueError> {
        if self.authority.is_some() || self.refused.is_some() || !self.child.terminal_is_empty() {
            return Err(invalid());
        }
        Ok(&mut self.accepted)
    }

    /// 📨 Transfers the typed failure into the caller's paid output slot.
    pub fn return_failure(
        &mut self, context: &AdvanceContext<'_, A>,
        output: &mut Option<semio_s_artifact_stdio_xlsx_base_native_packet::action_packet::ActionPacketFailure>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        check_context(context, cx)?;
        if self.authority.is_some() || self.accepted.is_some() { return Err(invalid().into()); }
        let Some(proof) = self.refused.as_mut() else { return Ok(false); };
        paid(cx, AdvanceFailureHandoff::take_demand(), |cx, effect| proof.take(cx, context, output, effect).result)
    }

    /// 🗝 Clears the typed failure metadata after its payload was returned.
    pub fn close_failure(
        &mut self, context: &AdvanceContext<'_, A>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        check_context(context, cx)?;
        if self.authority.is_some() { return Err(invalid().into()); }
        if self.refused.is_none() { return Ok(true); }
        paid(cx, AdvanceFailureHandoff::close_demand(), |cx, effect| {
            AdvanceFailureHandoff::close(cx, context, &mut self.refused, effect).result
        })
    }

    /// 🪶 Retires the read-only success proof after all worksheet users have returned.
    pub fn close_accepted(
        &mut self, context: &AdvanceContext<'_, A>, cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        check_context(context, cx)?;
        if self.authority.is_some() || !cx.original_retirement_active() { return Err(invalid().into()); }
        let Some(proof) = self.accepted.as_ref() else { return Ok(true); };
        if !proof.matches_context(cx, context) { return Err(invalid().into()); }
        let demand = RetirementDemand { copy_bytes: size_of::<Option<AdvanceHandoff>>(), depth: 1, ..Default::default() };
        paid(cx, demand, |_, effect| {
            if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
            self.accepted = None;
            Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
        })
    }

    /// 📭 Reports when the current packet exchange can be reused or retired.
    pub fn terminal_is_empty(&self) -> bool {
        self.authority.is_none() && self.child.terminal_is_empty() && self.child.effect.has_no_retained_custody()
            && self.success.terminal_is_empty() && self.failure.terminal_is_empty() && self.accepted.is_none() && self.refused.is_none()
    }

"""+s[start:]
a=s.index("fn check_context")
s=s[:a]+"""fn paid(
    cx: &mut StepContext<'_>, demand: RetirementDemand,
    run: impl FnOnce(&StepContext<'_>, &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<RetainedCloneStep, ValueError>,
) -> Result<bool, OriginalTurnFailure> {
    let waits = if cx.original_retirement_active() { cx.retirement_should_yield() } else { cx.should_yield() || cx.is_cancelled() };
    if waits || cx.fuel_remaining() == 0 || !cx.admit_work_step(demand)? { return Ok(false); }
    let grant = cx.retained_grant();
    let Some((result, work)) = cx.with_original_source_effect(grant, |cx, effect| run(cx, effect))? else { return Ok(false); };
    let complete = matches!(result, Ok(RetainedCloneStep::Complete(_)));
    receive_original_retained_work(cx, RetainedWorkOutcome { result, work })?;
    Ok(complete)
}

"""+s[a:]
with (o/"round.rs").open("x") as f:f.write(s)
print(hashlib.sha256((o/"round.rs").read_bytes()).hexdigest())
