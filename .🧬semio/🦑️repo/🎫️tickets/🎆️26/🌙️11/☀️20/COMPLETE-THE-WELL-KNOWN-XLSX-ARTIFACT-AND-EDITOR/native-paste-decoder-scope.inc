//! 🛬 Runs the native paste owners on the original job's typed decoder scope.
use super::{advance_producer::AdvanceContext, birth::BirthContext, bootstrap_owner::BootstrapOwner, round::AdvanceRound};
use semio_framework_job::{OriginalNativeReceivingOutcome, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedCloneStep, RetainedWorkPoll, ValueError};
use semio_framework_value_native_owned::native_decoding::NativeReceivingFailure;
use semio_plugin::ArtifactApp;
use std::pin::Pin;

/// 🧾 Keeps the native failure and the framework's independent Source and decoder refusal fields.
pub type NativePasteDecoderReceipt = OriginalNativeReceivingOutcome<Result<(), NativeReceivingFailure>>;

/// 🌱 Runs one admitted bootstrap child with its exact selected or already frozen offer.
pub fn receive_bootstrap<A: ArtifactApp>(
    mut bootstrap: Pin<&mut BootstrapOwner<A>>, context: &mut BirthContext<'_, A>, body: usize, maximum: u64,
    output: &mut Option<NativePasteDecoderReceipt>, cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    check_context(&context.ingress, cx)?;
    let (grant, body, maximum) = bootstrap.as_ref().receiving_offer(context, body, maximum)?;
    cx.with_native_receiving_exact_value(output, (grant, maximum), |native, offered| {
        if offered != grant { return Err(invalid()); }
        Ok(receipt(bootstrap.as_mut().poll(context, native, offered, body, maximum)))
    })
}

/// 📥 Runs one selected packet exchange while the product worker keeps its stable original slots.
pub fn receive_packet<A: ArtifactApp>(
    round: &mut AdvanceRound<A>, context: &mut AdvanceContext<'_, A>, output: &mut Option<NativePasteDecoderReceipt>,
    cx: &mut StepContext<'_>,
) -> Result<bool, OriginalTurnFailure> {
    check_context(context, cx)?;
    let (grant, body, maximum) = round.receiving_offer(context)?;
    cx.with_native_receiving_exact_value(output, (grant, maximum), |native, offered| {
        if offered != grant { return Err(invalid()); }
        Ok(receipt(round.receive(context, native, offered, body, maximum)))
    })
}

fn receipt(poll: RetainedWorkPoll<RetainedCloneStep, NativeReceivingFailure>) -> Result<(), NativeReceivingFailure> {
    match poll {
        RetainedWorkPoll::Pending { .. } => Ok(()),
        RetainedWorkPoll::Complete(turn) => turn.result.map(|_| ()),
    }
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

fn invalid() -> ValueError { ValueError::invariant("native paste receiving scope changed original custody or offer") }
