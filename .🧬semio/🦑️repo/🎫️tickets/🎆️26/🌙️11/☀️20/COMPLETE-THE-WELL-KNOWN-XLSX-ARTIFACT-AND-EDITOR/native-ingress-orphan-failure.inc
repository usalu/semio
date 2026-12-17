//! 🧾 Returns an original native decoder failure without converting it to a packet parse error.
use super::advance_producer::{AdvanceContext, AdvanceProducer};
use semio_framework_job::{OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError,
    retained_clone::{OriginalEffectAuthority, OriginalEffectReply, OriginalWorkBindingIdentity},
};
use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectOutcome;
use semio_framework_value_native_receiver_protocol::NativeReceivingChild;
use semio_plugin::ArtifactApp;
use std::mem::size_of;

#[derive(Clone, Copy)]
enum Phase { Bind, Transfer, Clear, Move }

/// 📦 Retains an exact native effect failure and its original Work binding through handback.
#[derive(Default)]
pub struct NativeFailureReturn {
    binding: Option<OriginalWorkBindingIdentity>,
    outcome: Option<NativeReceivingEffectOutcome<ValueError>>,
}

impl NativeFailureReturn {
    /// 📭 Reports when the native failure is in its caller-owned slot.
    pub fn terminal_is_empty(&self) -> bool { self.binding.is_none() && self.outcome.is_none() }

    fn phase(&self, child: &NativeReceivingChild<ValueError>) -> Result<Option<Phase>, ValueError> {
        Ok(match (self.binding.is_some(), self.outcome.is_some()) {
            (false, false) if child.effect.transfer_ready() && child.effect.resident_success_identity().is_err() => Some(Phase::Bind),
            (false, false) => None,
            (true, false) if child.effect.transfer_ready() && child.effect.resident_success_identity().is_err() => Some(Phase::Transfer),
            (true, true) if child.effect.has_no_retained_custody() && child.pending() => Some(Phase::Clear),
            (true, true) if child.effect.has_no_retained_custody() => Some(Phase::Move),
            _ => return Err(invalid()),
        })
    }

    /// 📏 Quotes the precise next original failure transfer or metadata clear.
    pub fn demand(&self, child: &NativeReceivingChild<ValueError>) -> Result<Option<RetirementDemand>, ValueError> {
        Ok(match self.phase(child)? {
            Some(Phase::Bind) => Some(copy(size_of::<Option<OriginalWorkBindingIdentity>>())),
            Some(Phase::Transfer) => Some(child.effect.transfer_demand()?),
            Some(Phase::Clear) => Some(copy(
                size_of_val(&child.demand) + size_of_val(&child.grant) + size_of_val(&child.work)
                + size_of_val(&child.ceiling) + size_of_val(&child.request) + size_of_val(&child.tag),
            )),
            Some(Phase::Move) => Some(copy(
                2 * size_of::<Option<NativeReceivingEffectOutcome<ValueError>>>() + size_of::<Option<OriginalWorkBindingIdentity>>(),
            )),
            None => None,
        })
    }

    /// 🛟 Advances one funded action and preserves the complete native effect outcome.
    pub fn advance<A: ArtifactApp>(
        &mut self, context: &AdvanceContext<'_, A>, child: &mut NativeReceivingChild<ValueError>,
        authority: &OriginalEffectAuthority<AdvanceProducer<A>>, output: &mut Option<NativeReceivingEffectOutcome<ValueError>>,
        cx: &mut StepContext<'_>,
    ) -> Result<bool, OriginalTurnFailure> {
        cx.original_source_parent()?.validate_borrowed_context(cx)?;
        authority.producer().check(context)?;
        if !cx.original_retirement_active() || !context.request.source_binding.matches(cx)
            || cx.original_source_turn_identity() != Some(context.turn) || cx.native_receiving_identity() != Some(context.decoder)
            || authority.has_pending_action() || output.is_some()
        {
            return Err(invalid().into());
        }
        let Some(phase) = self.phase(child)? else { return Ok(false); };
        let demand = self.demand(child)?.ok_or_else(invalid)?;
        if cx.retirement_should_yield() || cx.fuel_remaining() == 0 || !cx.admit_work_step(demand)? { return Ok(false); }
        let grant = cx.retained_grant();
        let Some((turn, observed)) = cx.with_original_source_effect(grant, |_, effect| {
            let start = effect.performed_boundary();
            let result = self.apply(phase, child, context, output, demand, effect);
            RetainedWorkOutcome { result, work: effect.performed_since(start).expect("native failure return Work") }
        })? else { return Ok(false); };
        if turn.work != observed { return Err(invalid().into()); }
        receive_original_retained_work(cx, turn)?;
        Ok(observed != 0)
    }

    fn apply<A: ArtifactApp>(
        &mut self, phase: Phase, child: &mut NativeReceivingChild<ValueError>, context: &AdvanceContext<'_, A>,
        output: &mut Option<NativeReceivingEffectOutcome<ValueError>>, demand: RetirementDemand, effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneStep, ValueError> {
        if effect.work_source_turn() != Some(context.turn)
            || self.binding.as_ref().is_some_and(|binding| !binding.matches_effect(effect))
        {
            return Err(invalid());
        }
        if matches!(phase, Phase::Transfer) {
            let mut reply = None;
            let completion = child.effect.transfer_into(&mut self.outcome, effect, OriginalEffectReply::borrow(&mut reply)?)?;
            drop(completion);
            return reply.ok_or_else(invalid)?;
        }
        if !effect.performed(1)? { return Ok(RetainedCloneStep::Progress(Default::default())); }
        match phase {
            Phase::Bind => self.binding = Some(OriginalWorkBindingIdentity::from_effect(effect)),
            Phase::Clear => {
                child.demand = None;
                child.grant = None;
                child.work = None;
                child.ceiling = None;
                child.request = None;
                child.tag = 0;
            }
            Phase::Move => {
                *output = self.outcome.take();
                self.binding = None;
            }
            Phase::Transfer => unreachable!("native failure has its own effect transfer"),
        }
        Ok(RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }
}

fn copy(copy_bytes: usize) -> RetirementDemand { RetirementDemand { copy_bytes, depth: 1, ..Default::default() } }
fn invalid() -> ValueError { ValueError::invariant("native receiving failure changed original custody") }
