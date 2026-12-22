//! 🪟️ Funded surface admission and source-bound ready raster lending.

use semio_framework_job::{InteractiveJobCloseStep, OriginalTurnFailure, StepContext};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetainedCloneStep, RetirementDemand, SharedUtf8, ValueError};
use semio_renderer_wgpu_scene_state::{self as state, PendingRasterSurface, RasterSurfaceAdmission};
use semio_ui_wgpu_hosting::scene_slots::ScenePaintStep;

pub(super) fn act<T>(cx: &mut StepContext<'_>, demand: RetirementDemand, work: u64, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> Result<(T, RetainedCloneProgress), ValueError>) -> Result<Option<T>, OriginalTurnFailure> {
    let grant = cx.retained_grant();
    if cx.should_yield() || !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) || cx.fuel_remaining() < work { return Ok(None); }
    let Some((result, performed)) = cx.with_original_source_effect(grant, |_, effect| run(effect))? else { return Ok(None); };
    match result {
        Ok((value, progress)) => { let receipt = cx.consume_retained(progress); cx.consume_work(performed); receipt?; Ok(Some(value)) },
        Err(error) => { cx.consume_work(performed); Err(OriginalTurnFailure::debit_original(error, cx)) },
    }
}

/// 🌱️ Publishes a surface only after its complete map and boxed owner are funded.
pub(in super::super) fn ensure_surface(host: &str, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    if state::PENDING_RASTER_STATE.with(|cell| cell.borrow().is_none()) {
        let (demand, work) = state::next_pending_raster_map_demand();
        let _ = act(cx, demand, work, state::advance_pending_raster_map)?;
        return Ok(false);
    }
    let (demand, work) = state::next_owned_raster_admission_demand(host);
    Ok(matches!(act(cx, demand, work, |effect| state::advance_owned_raster_admission(host, effect))?, Some(RasterSurfaceAdmission::Ready)))
}

/// ♻️ Returns a staged row and parser under their initiating custody.
pub(in super::super) fn retire(surface: &mut PendingRasterSurface, host: &str, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    if !cx.charge_work_units(host.len().saturating_add(1) as u64) || state::mounted_raster_row_host_matches(cx, host)? == Some(false) { return Ok(false); }
    if !matches!(state::cancel_owned_mounted_raster_row(surface, cx)?, InteractiveJobCloseStep::Complete { .. }) { return Ok(false); }
    surface.close_mounted_roster(cx)
}

/// 🧹️ Retires ready keys whose original allocation or generation no longer matches.
pub(in super::super) fn retire_stale_keys(surface: &mut PendingRasterSurface, generation: u64, source: Option<&SharedUtf8>, cx: &mut StepContext<'_>) -> Result<Option<ScenePaintStep>, OriginalTurnFailure> {
    let body = cx.retained_grant().maximum_copy_bytes;
    let (demand, _) = surface.next_stale_ready_demand(generation, source, body)?;
    let mut busy = true;
    semio_framework_job::close_original_source_effect_step(cx, demand, |effect| {
        let result = surface.retire_stale_ready(generation, source, effect).map(|(pending, progress)| { busy = pending; RetainedCloneStep::Progress(progress) });
        semio_framework_value::RetirementPollExit::settle(effect, result)
    })?;
    Ok(if busy { Some(ScenePaintStep::Pending) } else { None })
}

/// 🔑️ Lends ready keys only while the matching roster and original source remain live.
pub(in super::super) fn with_ready_keys<T>(host: &str, source: &SharedUtf8, generation: u64, cx: &mut StepContext<'_>, body: impl FnOnce(semio_renderer_wgpu_scene_state::ReadyCanvasRasterKeys<'_>) -> T) -> Result<Option<T>, OriginalTurnFailure> {
    let demand = RetirementDemand { depth: 1, ..Default::default() };
    act(cx, demand, 1, |effect| {
        state::PENDING_RASTER_STATE.with(|cell| {
            let state = cell.borrow();
            let Some(surface) = state.as_ref().and_then(|surfaces| surfaces.get(host)) else { return Ok((None, Default::default())); };
            match surface.lend_canvas_raster_keys(host, source, generation, effect)? {
                Some((keys, progress)) => Ok((Some(body(keys)), progress)),
                None => Ok((None, Default::default())),
            }
        })
    }).map(Option::flatten)
}
