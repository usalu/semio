//! ♻️ Funded retirement of raster ownership and escaped sources.

use super::{EscapedRasterSource, PendingRasterDecodeSlot, PendingRasterOffer, ReadyRetirement};
use semio_framework_job::{close_original_quoted_retained_step, InteractiveJobCloseStep, OriginalTurnFailure, RetainedCloneGrant, StepContext};
use semio_framework_value::{RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, RetirementDemand, ValueError};
use semio_ui_prepared::{PreparedRasterProducer, PreparedRasterRejected};

fn close_raster_slot<O>(
    slot: &mut Option<O>,
    cx: &mut StepContext<'_>,
    terminal: fn(&O) -> bool,
    demands: fn(&O, usize) -> Result<RetainedCloneGrant, ValueError>,
    close: fn(&mut O, RetainedCloneGrant) -> Result<InteractiveJobCloseStep, ValueError>,
) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    let Some(owner) = slot.as_mut() else {
        return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() });
    };
    if terminal(owner) {
        let copy_bytes = std::mem::size_of::<Option<O>>();
        let step = close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes, depth: 1, ..Default::default() }, 1, |_| {
            *slot = None;
            RetainedWorkOutcome::<RetainedCloneStep, ValueError> {
                result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })),
                work: 1,
            }
        })?;
        return Ok(if slot.is_none() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step });
    }
    let quote = demands(owner, cx.retained_grant().maximum_copy_bytes)?;
    let demand = RetirementDemand { copy_bytes: quote.maximum_copy_bytes, capacity_bytes: quote.maximum_capacity_bytes, release_bytes: quote.maximum_release_bytes, depth: quote.maximum_depth };
    close_original_quoted_retained_step(cx, demand, 1, |grant| {
        let result = close(owner, grant);
        let work = result.as_ref().map_or(0, |step| step.progress().copied_items as u128);
        let result = result.and_then(|step| step.admit(grant, terminal(owner))).map(|step| RetainedCloneStep::Progress(step.progress()));
        RetainedWorkOutcome { result, work }
    })
}

/// ♻️ Retires one raster owner and unlinks its slot only after its terminal witness.
pub fn close_pending_raster_producer(slot: &mut Option<PreparedRasterProducer>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    close_raster_slot(slot, cx, PreparedRasterProducer::terminal_is_empty, PreparedRasterProducer::next_close_demands, PreparedRasterProducer::close_step)
}

/// ↩️ Retires a refused raster and unlinks its slot only after its terminal witness.
pub fn close_raster_refusal(slot: &mut Option<PreparedRasterRejected>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    close_raster_slot(slot, cx, PreparedRasterRejected::terminal_is_empty, PreparedRasterRejected::next_close_demands, PreparedRasterRejected::close_step)
}

/// 🧩️ Retires one pending decode within the caller’s original effect.
pub fn close_pending_decode(slot: &mut Option<PendingRasterDecodeSlot>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    let Some(owner) = slot.as_mut() else { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }) };
    if owner.terminal_is_empty() {
        let bytes = std::mem::size_of::<Option<PendingRasterDecodeSlot>>();
        let step = close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, |_| {
            *slot = None;
            RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 }
        })?;
        return Ok(if slot.is_none() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step });
    }
    let body = cx.retained_grant().maximum_copy_bytes;
    let (demand, _) = owner.next_close_demand(body)?;
    semio_framework_job::close_original_effect_step(cx, demand, |effect| {
        let result = owner.close_step(body, effect);
        semio_framework_value::RetirementPollExit::settle(effect, result)
    })
}

/// 📨️ Retires one unaccepted raster offer within the caller’s original effect.
pub fn close_pending_offer(slot: &mut Option<PendingRasterOffer>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    let Some(owner) = slot.as_mut() else { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }) };
    if owner.terminal_is_empty() {
        let bytes = std::mem::size_of::<Option<PendingRasterOffer>>();
        let step = close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, |_| {
            *slot = None;
            RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 }
        })?;
        return Ok(if slot.is_none() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step });
    }
    let body = cx.retained_grant().maximum_copy_bytes;
    let (demand, _) = owner.next_close_demand(body)?;
    semio_framework_job::close_original_effect_step(cx, demand, |effect| {
        let result = owner.close_step(body, effect);
        semio_framework_value::RetirementPollExit::settle(effect, result)
    })
}

/// 🧾️ Retires one displaced ready raster within the caller’s original effect.
pub fn close_ready_retirement(slot: &mut Option<ReadyRetirement>, cx: &mut StepContext<'_>) -> Result<InteractiveJobCloseStep, OriginalTurnFailure> {
    let Some(owner) = slot.as_mut() else { return Ok(InteractiveJobCloseStep::Complete { progress: Default::default() }) };
    if owner.terminal_is_empty() {
        let bytes = std::mem::size_of::<Option<ReadyRetirement>>();
        let step = close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, |_| {
            *slot = None;
            RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 }
        })?;
        return Ok(if slot.is_none() { InteractiveJobCloseStep::Complete { progress: step.progress() } } else { step });
    }
    let body = cx.retained_grant().maximum_copy_bytes;
    let (demand, _) = owner.next_demand(body)?;
    semio_framework_job::close_original_effect_step(cx, demand, |effect| {
        let result = owner.close_step(body, effect);
        semio_framework_value::RetirementPollExit::settle(effect, result)
    })
}

/// 🔓️ Closes escaped pages and their original source lease without losing child authority.
pub fn close_escaped_raster_source(slot: &mut Option<EscapedRasterSource>, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    let Some(owner) = slot.as_mut() else { return Ok(true); };
    let body = cx.retained_grant().maximum_copy_bytes;
    if !owner.close_started() {
        let demand = RetirementDemand { copy_bytes: std::mem::size_of::<bool>(), depth: 1, ..Default::default() };
        semio_framework_job::close_original_source_effect_step(cx, demand, |effect| {
            let before = effect.performed_work();
            let result = owner.begin_close(effect).map(|progress| RetainedCloneStep::Progress(progress.unwrap_or_default())).map_err(semio_framework_value::OriginalRetirementFailure::from);
            semio_framework_value::RetainedWorkPoll::Complete(RetainedWorkOutcome { result, work: effect.performed_work() - before })
        })?;
        return Ok(false);
    }
    if !owner.terminal_is_empty() {
        let (demand, work) = owner.close_demand(body)?;
        if owner.requires_original_birth() || owner.requires_original_control() {
            let grant = cx.retained_grant();
            if cx.retirement_should_yield() || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || (cx.fuel_remaining() < work && !cx.fuel_turn_untouched()) { return Ok(false); }
            let birth = owner.requires_original_birth();
            let Some((result, performed)) = cx.with_original_source_effect(grant, |cx, effect| cx.with_native_retirement(|native| native.with_original_close(|original| {
                Ok(if birth { owner.close_original_birth_step(original, grant) } else { owner.close_original_step(original, body, effect) })
            })))? else { return Ok(false); };
            let poll = result?;
            let result = match poll {
                semio_framework_value::RetainedWorkPoll::Pending { .. } => Ok(RetainedCloneStep::Progress(Default::default())),
                semio_framework_value::RetainedWorkPoll::Complete(turn) => turn.result,
            };
            semio_framework_job::receive_original_retained_work(cx, RetainedWorkOutcome { result, work: performed })?;
        } else {
            semio_framework_job::close_original_source_effect_step(cx, demand, |effect| owner.close_step(body, effect))?;
        }
        return Ok(false);
    }
    let bytes = std::mem::size_of::<Option<EscapedRasterSource>>();
    close_original_quoted_retained_step(cx, RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, |_| {
        *slot = None;
        RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })), work: 1 }
    })?;
    Ok(false)
}

