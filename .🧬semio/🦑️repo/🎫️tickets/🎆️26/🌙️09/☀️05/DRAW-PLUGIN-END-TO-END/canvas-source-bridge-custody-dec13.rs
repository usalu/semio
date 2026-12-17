/// 📥 Starts the source bridge without losing its owner if Work settlement refuses after entry.
pub fn begin_bridge_on_step(
    cx:&mut semio_framework_job::StepContext<'_>,
    bundle:&mut Option<CanvasMountedSourceBundle>,
    owner:&mut Option<CanvasSourceSequenceBridge>,
    epochs:[u64;3],depth:u8,maximum_layers:usize,maximum_rasters:usize,
) -> Result<bool,semio_framework_job::OriginalTurnFailure> {
    use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome};
    if owner.is_some() { return Ok(true); }
    let grant=cx.retained_grant();
    let Some((result,work))=cx.with_original_source_effect(grant,|_,effect| {
        let Some((bridge, progress))=CanvasSourceSequenceBridge::begin_original(bundle,epochs,depth,maximum_layers,maximum_rasters,effect)? else {
            return Ok(None);
        };
        *owner=Some(bridge);
        Ok::<_,ValueError>(Some(progress))
    })? else { return Ok(false); };
    let entered=result.as_ref().is_ok_and(Option::is_some);
    if entered || result.is_err() || work!=0 {
        semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{
            result:result.map(|progress|RetainedCloneStep::Progress(progress.unwrap_or_default())),
            work,
        })?;
    }
    Ok(entered)
}

/// 🌱 Pays one original source sequence-birth turn without losing a partially created owner.
pub fn birth_bridge_on_step(
    cx:&mut semio_framework_job::StepContext<'_>,
    bridge:&mut CanvasSourceSequenceBridge,
) -> Result<bool,semio_framework_job::OriginalTurnFailure> {
    use semio_framework_value::{RetainedCloneStep,RetainedWorkOutcome};
    let grant=cx.retained_grant();
    let Some((result,work))=cx.with_original_source_effect(grant,|_,effect|bridge.birth_step_original(effect))? else {
        return Ok(false);
    };
    let entered=result.as_ref().is_ok_and(Option::is_some);
    if entered || result.is_err() || work!=0 {
        semio_framework_job::receive_original_retained_work(cx,RetainedWorkOutcome{
            result:result.map(|progress|RetainedCloneStep::Progress(progress.unwrap_or_default())),
            work,
        })?;
    }
    Ok(entered)
}
