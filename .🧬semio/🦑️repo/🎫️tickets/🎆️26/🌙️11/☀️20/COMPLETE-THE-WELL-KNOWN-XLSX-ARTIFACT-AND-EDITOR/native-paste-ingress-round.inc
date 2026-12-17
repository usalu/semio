//! 🧾 Drives one selected native paste packet exchange through paid settlement.
use super::{
    advance_producer::{AdvanceContext, AdvanceProducer},
    failure::{AdvanceFailure, AdvanceFailureHandoff, AdvanceFailurePlan},
    recover::{self, AdvanceRecovery},
    submit,
    success::{AdvanceHandoff, AdvanceSuccess, AdvanceSuccessPlan},
};
use semio_framework_job::{OriginalTurnFailure, StepContext, receive_original_retained_work};
use semio_framework_value::{
    RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll,
    RetirementDemand, ValueError, retained_clone::OriginalEffectAuthority,
};
use semio_framework_value_native_owned::native_decoding::{NativeDecodeControl, NativeReceivingFailure};
use semio_framework_value_native_receiver_protocol::NativeReceivingChild;
use semio_plugin::ArtifactApp;
use std::mem::size_of;

enum Settlement { Success(AdvanceSuccessPlan), Failure(AdvanceFailurePlan) }

impl Settlement {
    fn quote(self: &Self) -> (RetirementDemand, u64) {
        match *self { Self::Success(plan) => plan.quote(), Self::Failure(plan) => plan.quote() }
    }
}

/// 📦 Owns one packet receiving child, its selected producer and its exact handoff.
pub struct AdvanceRound<A: ArtifactApp> {
    authority: Option<OriginalEffectAuthority<AdvanceProducer<A>>>,
    child: NativeReceivingChild<ValueError>,
    success: AdvanceSuccess,
    failure: AdvanceFailure,
    accepted: Option<AdvanceHandoff>,
    refused: Option<AdvanceFailureHandoff>,
}

impl<A: ArtifactApp> Default for AdvanceRound<A> {
    fn default() -> Self {
        Self {
            authority: None, child: Default::default(), success: Default::default(), failure: Default::default(),
            accepted: None, refused: None,
        }
    }
}

impl<A: ArtifactApp> AdvanceRound<A> {
    /// 🌱 Lends the resident output slot to the paid PlanBirth operation.
    pub fn bootstrap_output(&mut self) -> Result<&mut Option<OriginalEffectAuthority<AdvanceProducer<A>>>, ValueError> {
        if !self.child.terminal_is_empty() || !self.child.effect.has_no_retained_custody()
            || !self.success.terminal_is_empty() || !self.failure.terminal_is_empty()
            || self.accepted.is_some() || self.refused.is_some()
        {
            return Err(invalid());
        }
        Ok(&mut self.authority)
    }

    /// 🔎 Quotes the exact initial native offer or the previously frozen offer.
    pub fn receiving_offer(&self, context: &AdvanceContext<'_, A>) -> Result<(RetainedCloneGrant, usize, u64), ValueError> {
        let authority = self.authority.as_ref().ok_or_else(invalid)?;
        authority.producer().check(context)?;
        if self.accepted.is_some() || self.refused.is_some() || self.settlement(context)?.is_some() {
            return Err(invalid());
        }
        let (demand, work, items, body, maximum) = authority.producer().quote();
        let grant = if self.child.pending() {
            let grant = self.child.grant.ok_or_else(invalid)?;
            if self.child.demand != Some(demand) || self.child.work != Some(work)
                || self.child.ceiling != Some(maximum) || self.child.request != Some((body, maximum))
                || !authority.producer().admits(grant)
            {
                return Err(invalid());
            }
            grant
        } else {
            if authority.has_pending_action() || !self.child.terminal_is_empty()
                || !self.child.effect.has_no_retained_custody()
            {
                return Err(invalid());
            }
            RetainedCloneGrant {
                maximum_items: items, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes,
                maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth,
            }
        };
        Ok((grant, body, maximum))
    }

    /// 📥 Starts or resumes the selected child on the caller's genuine native decoder.
    pub fn receive(
        &mut self, context: &mut AdvanceContext<'_, A>, native: &mut NativeDecodeControl<'_>,
        grant: RetainedCloneGrant, body: usize, maximum: u64,
    ) -> RetainedWorkPoll<RetainedCloneStep, NativeReceivingFailure> {
        match self.receiving_offer(context) {
            Ok(offer) if offer == (grant, body, maximum) => {}
            Err(error) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(error.into()), work: 0 }),
            Ok(_) => return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invalid().into()), work: 0 }),
        }
        submit::receive(context, &mut self.child, self.authority.as_mut().expect("checked original packet authority"),
            native, grant, body, maximum)
    }

    /// 🛟 Recovers the already pending original native action and retains its exact outcome.
    pub fn recover(
        &mut self, context: &mut AdvanceContext<'_, A>, cx: &mut StepContext<'_>,
    ) -> Result<AdvanceRecovery, OriginalTurnFailure> {
        self.receiving_offer(context)?;
        if !self.child.pending() { return Err(invalid().into()); }
        recover::recover(cx, context, &mut self.child, self.authority.as_mut().ok_or_else(invalid)?)
    }

    fn settlement(&self, context: &AdvanceContext<'_, A>) -> Result<Option<Settlement>, ValueError> {
        let Some(authority) = self.authority.as_ref() else { return Ok(None); };
        let success = self.success.plan(context, &self.child, authority, &self.accepted)?;
        let failure = self.failure.plan(context, &self.child, authority, &self.refused)?;
        match (success, failure) {
            (Some(plan), None) => Ok(Some(Settlement::Success(plan))),
            (None, Some(plan)) => Ok(Some(Settlement::Failure(plan))),
            (None, None) => Ok(None),
            (Some(_), Some(_)) => Err(invalid()),
        }
    }

    /// 📏 Reports exactly the next paid receipt step without moving that receipt.
    pub fn settlement_demand(&self, context: &AdvanceContext<'_, A>) -> Result<Option<(RetirementDemand, u64)>, ValueError> {
        Ok(self.settlement(context)?.map(|plan| plan.quote()))
    }

    /// 🧾 Advances the original success or typed packet failure through its existing settlement.
    pub fn settle(&mut self, context: &mut AdvanceContext<'_, A>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
        check_context(context, cx)?;
        let Some(plan) = self.settlement(context)? else { return Ok(false); };
        let (demand, work) = plan.quote();
        let waits = if cx.original_retirement_active() { cx.retirement_should_yield() } else { cx.is_cancelled() || cx.should_yield() };
        if waits || cx.fuel_remaining() < work || !cx.admit_work_step(demand)? { return Ok(false); }
        let authority = self.authority.as_ref().ok_or_else(invalid)?;
        let grant = cx.retained_grant();
        let Some((turn, observed)) = cx.with_original_source_effect(grant, |_, effect| match plan {
            Settlement::Success(plan) => self.success.advance(plan, context, &mut self.child, authority, &mut self.accepted, effect),
            Settlement::Failure(plan) => self.failure.advance(plan, context, &mut self.child, authority, &mut self.refused, effect),
        })? else { return Ok(false); };
        let progress = turn.result.as_ref().map_or_else(|error| error.retained_progress(), |step| step.progress());
        if observed != turn.work { return Err(invalid().with_retained_progress(progress).into()); }
        receive_original_retained_work(cx, RetainedWorkOutcome { result: turn.result, work: observed })?;
        Ok(observed != 0)
    }

    /// 🔖 Borrows the surviving success proof for the worksheet route.
    pub fn accepted(&self) -> Option<&AdvanceHandoff> { self.accepted.as_ref() }

    /// 🪪 Borrows the original typed packet failure for responsible handback.
    pub fn refused(&self) -> Option<&AdvanceFailureHandoff> { self.refused.as_ref() }
}

fn check_context<A: ArtifactApp>(context: &AdvanceContext<'_, A>, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if !context.request.source_binding.matches(cx) || cx.native_receiving_identity() != Some(context.decoder)
        || cx.original_source_turn_identity() != Some(context.turn)
    {
        return Err(invalid().into());
    }
    Ok(())
}

fn invalid() -> ValueError { ValueError::invariant("native paste packet round changed original custody") }
