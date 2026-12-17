/// 🧭 Admits a managed scene before its retained painter may run.
fn prepare_mounted_scene_slot(
    producer: &mut Option<Box<dyn crate::retained_document_consumer::UiDocumentProducerRetirement>>,
    slot: &semio_ui_wgpu_hosting::scene_slots::SceneSlot<'_>,
    output: &mut semio_ui_wgpu_hosting::scene_slots::SceneFrameOutput,
    cursor: &mut semio_ui_wgpu_hosting::scene_slots::ScenePaintCursor,
    window_id: &str,
    window_generation: u64,
    cx: &mut semio_framework_job::StepContext<'_>,
) -> Option<semio_ui_wgpu_hosting::scene_slots::ScenePaintStep> {
    use crate::retained_document_consumer::{UiDocumentProducerScope, UiDocumentProducerStep};
    use semio_ui_wgpu_hosting::scene_slots::ScenePaintStep;
    let producer = producer.as_deref_mut()?;
    match producer.scope(slot, window_id, window_generation) {
        UiDocumentProducerScope::Unmanaged => return None,
        UiDocumentProducerScope::Stale => return Some(ScenePaintStep::Fault),
        UiDocumentProducerScope::Managed => {}
    }
    if cx.should_yield() { return Some(ScenePaintStep::Pending); }
    let before = producer.progress_witness();
    let step = match producer.prepare_original_step(slot, output, window_id, window_generation, cx) {
        Ok(step) => step,
        Err(_) => return Some(ScenePaintStep::Fault),
    };
    let after = producer.progress_witness();
    if after < before || matches!(step, UiDocumentProducerStep::Installed) && after == before { return Some(ScenePaintStep::Fault); }
    if after > before && cursor.observe_external_progress(after).is_err() { return Some(ScenePaintStep::Fault); }
    let installed = output.get_mut::<CanvasMountedFrameEffects>().is_some_and(|effects| effects.matches(slot));
    Some(match (step, installed) {
        (UiDocumentProducerStep::Pending, false) | (UiDocumentProducerStep::Installed, true) => ScenePaintStep::Pending,
        _ => ScenePaintStep::Fault,
    })
}
