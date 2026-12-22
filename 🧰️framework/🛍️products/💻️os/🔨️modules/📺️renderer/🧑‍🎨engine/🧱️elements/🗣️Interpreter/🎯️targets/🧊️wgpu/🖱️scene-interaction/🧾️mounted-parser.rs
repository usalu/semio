//! 🧾️ Funded turns for one original mounted raster JSON roster.

use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_pack_json::{JsonError, JsonReadLimits, MAX_DEPTH};
use semio_framework_value::{native_decoding::NativeDecodeControl, retirement::controlled::ControlledRetirement, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, SharedUtf8, ValueError};
use semio_renderer_wgpu_scene_state::PendingRasterSurface;
use std::mem::size_of;

pub(super) fn limits() -> JsonReadLimits {
    JsonReadLimits { maximum_bytes: u64::MAX, maximum_allocation_bytes: usize::MAX, maximum_depth: MAX_DEPTH as usize, maximum_items: u64::MAX }
}

/// 📖️ Advances one original JSON roster action and retains any owned parse refusal.
pub(super) fn advance(surface: &mut PendingRasterSurface, source: &SharedUtf8, generation: u64, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    let issuer = cx.original_source_turn_identity().ok_or_else(|| ValueError::invariant("mounted raster parser requires original source"))?.issuer();
    if surface.roster_source.is_some_and(|original| original != issuer) { return Ok(false); }
    if surface.roster_source.is_none() {
        if !cx.charge_retained_item(std::mem::size_of_val(&surface.roster_source), 0, 0)? { return Ok(false); }
        surface.roster_source = Some(issuer);
        return Ok(false);
    }
    if surface.roster_failure.is_some() { return Err(ValueError::invariant("mounted raster JSON refused").into()); }
    if surface.mounted_roster.is_born() && !surface.mounted_roster.matches(source, generation) { return Err(ValueError::invariant("mounted raster original source changed").into()); }
    if surface.mounted_roster.complete(source, generation) { return Ok(true); }
    if cx.should_yield() { return Ok(false); }
    let overhead = size_of::<Option<ControlledRetirement<JsonError>>>() + size_of::<bool>() + size_of::<RetainedCloneProgress>();
    let mut grant = cx.retained_grant();
    let demand = if surface.mounted_roster.is_born() { RetirementDemand { depth: 1, ..Default::default() } } else { surface.mounted_roster.birth_demand() };
    let continuation = 2 * size_of::<Option<semio_framework_value::native_decoding::NativeDecodeContinuation>>();
    let work = surface.mounted_roster.next_work(source, generation)?.checked_add(2).ok_or_else(|| ValueError::invariant("mounted raster work quote overflow"))?;
    if grant.maximum_items < 3 || grant.maximum_depth < demand.depth || grant.maximum_copy_bytes < demand.copy_bytes.saturating_add(overhead).saturating_add(continuation) || grant.maximum_capacity_bytes < demand.capacity_bytes || grant.maximum_release_bytes < demand.release_bytes || cx.fuel_remaining() < work { return Ok(false); }
    if !cx.charge_retained_item(continuation, 0, 0)? { return Ok(false); }
    grant = cx.retained_grant();
    if grant.maximum_items < 2 || grant.maximum_copy_bytes < overhead { return Ok(false); }
    let cancel = cx.borrowed_original_cancel_token()?;
    let clock = cx.clock_source();
    let deadline = cx.deadline_us();
    let mut accepted = |_| !cancel.is_cancelled_now() && clock().is_some_and(|now| now < deadline);
    let mut native = match surface.roster_decode.take() {
        Some(original) => match NativeDecodeControl::resume(original, &mut accepted) {
            Ok(native) => native,
            Err((error, original)) => { surface.roster_decode = Some(original); return Err(error.into()); }
        },
        None => NativeDecodeControl::new_retained(&mut accepted),
    };
    let turn = cx.with_original_source_effect(grant, |_, effect| -> Result<(Option<RetainedCloneStep>, RetainedCloneProgress), ValueError> {
        if !effect.funds(RetirementDemand { copy_bytes: overhead, depth: 1, ..Default::default() }, 1)? || !effect.performed(1)? { return Ok((None, RetainedCloneProgress::default())); }
        let mut child = effect.grant(); child.maximum_items -= 1; child.maximum_copy_bytes -= overhead;
        let result = if surface.mounted_roster.is_born() {
            surface.mounted_roster.step(source, generation, &mut native, &mut effect.nested(child))
        } else {
            surface.mounted_roster.birth_step(source, generation, limits(), &mut effect.nested(child))
        };
        match result {
            Ok(result) => Ok((Some(result.step), result.step.progress())),
            Err(error) => {
                let mut progress = if surface.mounted_roster.is_born() { surface.mounted_roster.last_failure_progress() } else { match &error { JsonError::Native(error) => error.retained_progress(), _ => RetainedCloneProgress::default() } };
                progress.copied_items = progress.copied_items.saturating_add(1);
                progress.copied_bytes = progress.copied_bytes.saturating_add(overhead);
                surface.roster_failure = Some(ControlledRetirement::retain(error));
                Ok((None, progress))
            }
        }
    });
    surface.roster_decode = Some(match native.pause() { Ok(paused) => paused, Err((error, _native)) => return Err(error.into()) });
    let Some((result, performed)) = turn? else { return Ok(false); };
    let (_step, progress) = match result { Ok(value) => value, Err(error) => { cx.consume_work(performed); return Err(OriginalTurnFailure::debit_original(error, cx)); } };
    let receipt = cx.consume_retained(progress);
    cx.consume_work(performed);
    receipt?;
    if surface.roster_failure.is_some() { return Err(ValueError::invariant("mounted raster JSON refused").into()); }
    Ok(surface.mounted_roster.complete(source, generation))
}

/// 🧵️ Advances an escaped URI under the same retained decoder and original source effect.
pub(super) fn advance_escaped(surface: &mut PendingRasterSurface, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    let owner = surface.escaped_source.as_ref().ok_or_else(|| ValueError::invariant("escaped raster owner missing"))?;
    if owner.failed() { return Err(ValueError::invariant("escaped raster JSON refused").into()); }
    if owner.decoded().is_some() { return Ok(true); }
    if cx.should_yield() { return Ok(false); }
    let grant = cx.retained_grant();
    let cancel = cx.borrowed_original_cancel_token()?;
    let clock = cx.clock_source();
    let deadline = cx.deadline_us();
    let mut accepted = |_| !cancel.is_cancelled_now() && clock().is_some_and(|now| now < deadline);
    let mut native = NativeDecodeControl::new_retained(&mut accepted);
    let result = cx.with_original_source_effect(grant, |_, effect| surface.escaped_source.as_mut().unwrap().advance(&mut native, effect));
    let Some((poll, performed)) = result? else { return Ok(false); };
    let outcome = match poll {
        semio_framework_value::RetainedWorkPoll::Pending { .. } => Ok(RetainedCloneStep::Progress(Default::default())),
        semio_framework_value::RetainedWorkPoll::Complete(turn) => turn.result,
    };
    semio_framework_job::receive_original_retained_work(cx, semio_framework_value::RetainedWorkOutcome { result: outcome, work: performed })?;
    let owner = surface.escaped_source.as_ref().unwrap();
    if owner.failed() { return Err(ValueError::invariant("escaped raster JSON refused").into()); }
    Ok(owner.decoded().is_some())
}
