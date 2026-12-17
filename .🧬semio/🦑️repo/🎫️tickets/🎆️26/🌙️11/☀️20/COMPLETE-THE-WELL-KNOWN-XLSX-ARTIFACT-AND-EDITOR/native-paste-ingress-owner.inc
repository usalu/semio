//! 🧭 Joins native bootstrap and packet rounds under the same stable request owner.
use super::{
    advance_producer::AdvanceContext, birth::BirthContext, bootstrap_owner::{BootstrapOwner, BootstrapPhase},
    decoder_scope::{NativePasteDecoderReceipt, receive_bootstrap, receive_packet}, plan::AdvancePlan, round::AdvanceRound,
    settle::BirthResult, success::AdvanceHandoff,
};
use semio_framework_job::{
    InteractiveJobCloseStep, OriginalConstructionAdmission, OriginalTurnFailure, StepContext,
    close_original_effect_step, receive_original_retained_work,
};
use semio_framework_value::{
    RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetainedWorkPoll,
    RetirementDemand, ValueError, retained_clone::{RetainedCloneClose, retirement::RetireOwned},
};
use semio_framework_value_native_owned::native_decoding::NativeReceivingEffectOutcome;
use semio_plugin::{ArtifactApp, ArtifactReservedToolJobRequest};
use semio_s_artifact_stdio_xlsx_base_native_packet::{
    action_packet::{ActionPacket, ActionPacketFailure, ActionPacketStatus}, action_source::OwnedArgumentSource,
};
use std::{mem::size_of, pin::Pin};

/// 🚦 Reports the exact native ingress result without consuming its original owner.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NativeIngressStep { Pending, NativeReady, TextReady, DecoderFailure, BootstrapFailure, PacketFailure }

/// 📦 Keeps the original argument, packet, receipt and both native children in one pinned owner.
pub struct NativePasteIngress<A: ArtifactApp> {
    source: Option<OwnedArgumentSource>,
    packet: Option<ActionPacket>,
    status: Option<ActionPacketStatus>,
    failure: Option<ActionPacketFailure>,
    plan: Option<AdvancePlan<A>>,
    bootstrap: BootstrapOwner<A>,
    bootstrap_admission: OriginalConstructionAdmission,
    bootstrap_result: Option<BirthResult>,
    bootstrap_failure: Option<NativeReceivingEffectOutcome<ValueError>>,
    round: AdvanceRound<A>,
    receipt: Option<NativePasteDecoderReceipt>,
    receipt_close: RetainedCloneClose,
}

impl<A: ArtifactApp> Default for NativePasteIngress<A> {
    fn default() -> Self {
        Self {
            source: None, packet: None, status: None, failure: None, plan: None,
            bootstrap: Default::default(), bootstrap_admission: Default::default(), bootstrap_result: None,
            bootstrap_failure: None, round: Default::default(), receipt: None, receipt_close: Default::default(),
        }
    }
}

impl<A: ArtifactApp> NativePasteIngress<A> {
    /// ⏭ Executes one bootstrap, native receiving, typed settlement or handoff phase.
    pub fn advance(
        self: Pin<&mut Self>, request: &mut ArtifactReservedToolJobRequest<A>, depth: usize,
        cx: &mut StepContext<'_>,
    ) -> Result<NativeIngressStep, OriginalTurnFailure> {
        original(request, cx)?;
        if cx.is_cancelled() { return Ok(NativeIngressStep::Pending); }

        // The bootstrap and packet fields stay in their pinned allocation for all native turns.
        let this = unsafe { self.get_unchecked_mut() };
        if this.receipt.as_ref().is_some_and(|receipt| receipt.source_refusal.is_some() || !matches!(&receipt.call, Ok(Ok(())))) {
            return Ok(NativeIngressStep::DecoderFailure);
        }
        if this.receipt.is_some() || !this.receipt_close.is_empty() {
            cx.with_original_retirement(|cx| retire_outcome(&mut this.receipt, &mut this.receipt_close, cx))?;
            return Ok(NativeIngressStep::Pending);
        }
        let Self {source,packet,status,failure,plan,bootstrap,bootstrap_admission,bootstrap_result,bootstrap_failure,round,receipt,..}=this;
        let mut bootstrap = unsafe { Pin::new_unchecked(bootstrap) };
        let mut context = context(request, source, packet, status, failure, depth, cx)?;
        if plan.is_some() || !bootstrap.as_ref().terminal_is_empty() {
            let mut context = BirthContext { ingress: context, plan, output: round.bootstrap_output()? };
            let phase = bootstrap.as_ref().phase(&context)?;
            match phase {
                BootstrapPhase::Admit => { bootstrap.as_mut().admit(&context, cx, bootstrap_admission)?; }
                BootstrapPhase::Receive => {
                    let quote = bootstrap.as_ref().receiving_offer(&context, 0, 1)?;
                    receive_bootstrap(bootstrap.as_mut(), &mut context, quote.0.maximum_copy_bytes, 1, receipt, cx)?;
                }
                BootstrapPhase::Settle(step) => {
                    let (demand, work) = step.quote();
                    paid(cx, demand, work, |effect| bootstrap.as_mut().settle(step, &context, effect))?;
                }
                BootstrapPhase::Finish => {
                    paid(cx, BootstrapOwner::<A>::finish_demand(), 1, |effect| bootstrap.as_mut().finish(&context, effect))?;
                }
                BootstrapPhase::Transfer => {
                    paid(cx, BootstrapOwner::<A>::transfer_demand()?, 1, |effect| {
                        let outcome = bootstrap.as_mut().transfer(&context, effect);
                        RetainedWorkOutcome {
                            result: outcome.result.map(|progress| progress.map_or_else(
                                || RetainedCloneStep::Progress(Default::default()), RetainedCloneStep::Complete,
                            )),
                            work: outcome.work,
                        }
                    })?;
                }
                BootstrapPhase::Handback => {
                    paid(cx, BootstrapOwner::<A>::outcome_demand(), 1, |effect| {
                        bootstrap.as_mut().take_outcome(&context, bootstrap_result, bootstrap_failure, effect)
                    })?;
                }
                BootstrapPhase::Retire => {
                    paid(cx, BootstrapOwner::<A>::retirement_demand(), 1, |effect| bootstrap.as_mut().retire(&context, effect))?;
                }
            }
            return Ok(NativeIngressStep::Pending);
        }

        if matches!(bootstrap_result, Some(BirthResult::Failure)) || bootstrap_failure.is_some() {
            return Ok(NativeIngressStep::BootstrapFailure);
        }
        if bootstrap_result.is_some() {
            let bytes = size_of::<Option<BirthResult>>();
            replace_slot(cx, bytes, || *bootstrap_result = None)?;
            return Ok(NativeIngressStep::Pending);
        }
        if round.refused().is_some() {
            if round.authority_is_resident() { round.release_authority(&context, cx)?; return Ok(NativeIngressStep::Pending); }
            return Ok(NativeIngressStep::PacketFailure);
        }
        if let Some(proof) = round.accepted() {
            let status = proof.status();
            if round.authority_is_resident() { round.release_authority(&context, cx)?; return Ok(NativeIngressStep::Pending); }
            return Ok(match status {
                Some(ActionPacketStatus::NativeReady) => NativeIngressStep::NativeReady,
                Some(ActionPacketStatus::Text) => NativeIngressStep::TextReady,
                None | Some(ActionPacketStatus::Pending) => {
                    let bytes = size_of::<Option<AdvanceHandoff>>();
                    let slot = round.accepted_slot()?;
                    replace_slot(cx, bytes, || *slot = None)?;
                    NativeIngressStep::Pending
                }
            });
        }
        if round.settlement_demand(&context)?.is_some() {
            round.settle(&mut context, cx)?;
            return Ok(NativeIngressStep::Pending);
        }
        if round.authority_is_resident() {
            receive_packet(round, &mut context, receipt, cx)?;
            return Ok(NativeIngressStep::Pending);
        }

        let (grant, maximum) = cx.native_receiving_preview();
        let body = grant.maximum_copy_bytes;
        let bytes = size_of::<Option<AdvancePlan<A>>>();
        let Some(next) = AdvancePlan::prepare(&context, cx, body, maximum)? else { return Ok(NativeIngressStep::Pending); };
        replace_slot(cx, bytes, || *plan = Some(next))?;
        Ok(NativeIngressStep::Pending)
    }

    /// 🪢 Lends the original terminal proof and packet together to the worksheet or text worker.
    pub fn with_ready_packet<R>(
        self: Pin<&mut Self>, request: &mut ArtifactReservedToolJobRequest<A>, depth: usize, cx: &mut StepContext<'_>,
        run: impl FnOnce(&AdvanceHandoff, &mut AdvanceContext<'_, A>, &mut StepContext<'_>) -> Result<R, OriginalTurnFailure>,
    ) -> Result<R, OriginalTurnFailure> {
        original(request, cx)?;
        // This only borrows the pinned slots, including the packet held by the completed advance round.
        let this = unsafe { self.get_unchecked_mut() };
        let proof = this.round.accepted().filter(|proof| matches!(proof.status(), Some(ActionPacketStatus::NativeReady | ActionPacketStatus::Text))).ok_or_else(invalid)?;
        if this.round.authority_is_resident() || this.receipt.is_some() || !this.receipt_close.is_empty() {
            return Err(invalid().into());
        }
        let mut context = context(request, &mut this.source, &mut this.packet, &mut this.status, &mut this.failure, depth, cx)?;
        if !proof.matches_context(cx, &context) { return Err(invalid().into()); }
        run(proof, &mut context, cx)
    }

    /// 🧾 Borrows all independent decoder faults together until the original failure path retires them.
    pub fn decoder_receipt(self: Pin<&Self>) -> Option<&NativePasteDecoderReceipt> {
        self.get_ref().receipt.as_ref()
    }

    /// 🪪 Borrows the exact bootstrap failure envelope for the original error path.
    pub fn bootstrap_failure(self: Pin<&Self>) -> Option<&NativeReceivingEffectOutcome<ValueError>> {
        self.get_ref().bootstrap_failure.as_ref()
    }
}

fn context<'a, A: ArtifactApp>(
    request: &'a mut ArtifactReservedToolJobRequest<A>, source: &'a mut Option<OwnedArgumentSource>,
    packet: &'a mut Option<ActionPacket>, status: &'a mut Option<ActionPacketStatus>, failure: &'a mut Option<ActionPacketFailure>,
    depth: usize, cx: &StepContext<'_>,
) -> Result<AdvanceContext<'a, A>, ValueError> {
    Ok(AdvanceContext {
        request, source, packet, status, failure, depth,
        turn: cx.original_source_turn_identity().ok_or_else(invalid)?,
        decoder: cx.native_receiving_identity().ok_or_else(invalid)?,
    })
}

fn original<A: ArtifactApp>(request: &ArtifactReservedToolJobRequest<A>, cx: &StepContext<'_>) -> Result<(), OriginalTurnFailure> {
    cx.original_source_parent()?.validate_borrowed_context(cx)?;
    if request.tool_id != "paste" || !request.source_binding.matches(cx) { return Err(invalid().into()); }
    Ok(())
}

fn retire_outcome<T: RetireOwned>(
    outcome: &mut Option<T>, close: &mut RetainedCloneClose, cx: &mut StepContext<'_>,
) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    let body = cx.retained_grant().maximum_copy_bytes;
    let demand = close.next_owner_demands::<T>(outcome.is_some(), &None, body)?;
    close_original_effect_step(cx, demand, |effect| {
        if close.is_empty() {
            let turn = close.begin_granted(outcome, effect);
            RetainedWorkPoll::Complete(RetainedWorkOutcome {
                work: turn.work,
                result: turn.result.map(|step| step.unwrap_or_else(|| RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
            })
        } else { close.step_granted(body, effect) }
    })
}

fn replace_slot(cx: &mut StepContext<'_>, bytes: usize, update: impl FnOnce()) -> Result<bool, OriginalTurnFailure> {
    let demand = RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() };
    paid(cx, demand, 1, |effect| {
        let start = effect.performed_boundary();
        let result = effect.performed(1).map(|admitted| {
            if !admitted { return RetainedCloneStep::Progress(Default::default()); }
            update();
            RetainedCloneStep::Complete(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })
        });
        RetainedWorkOutcome { result, work: effect.performed_since(start).expect("native ingress slot work") }
    })
}

fn paid(
    cx: &mut StepContext<'_>, demand: RetirementDemand, work: u64,
    run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkOutcome,
) -> Result<bool, OriginalTurnFailure> {
    let waits = if cx.original_retirement_active() { cx.retirement_should_yield() } else { cx.should_yield() || cx.is_cancelled() };
    if waits || cx.fuel_remaining() < work || !cx.admit_work_step(demand)? { return Ok(false); }
    let grant = cx.retained_grant();
    let Some((turn, observed)) = cx.with_original_source_effect(grant, |_, effect| run(effect))? else { return Ok(false); };
    if turn.work != observed { return Err(invalid().into()); }
    let complete = matches!(turn.result, Ok(RetainedCloneStep::Complete(_)));
    receive_original_retained_work(cx, turn)?;
    Ok(complete)
}

fn invalid() -> ValueError { ValueError::invariant("native paste ingress changed original custody") }
