use semio_renderer_wgpu_scene_state::{
    accept_canvas_scene_frame, CanvasSceneAcceptance, CanvasSceneAdmission, CanvasSceneUpdates,
};
use semio_ui_wgpu_hosting::scene_slots::SceneFrameOutputBatch;

#[derive(Debug)]
pub enum CanvasFrameCommitError<E> {
    Pending,
    Superseded,
    Refused(CanvasSceneAdmission),
    Surface(E),
}

/// 🏁 Publishes a sealed group of Canvas updates with its checked platform presentation.
pub fn commit_prepared_canvas_frame<E>(
    outputs: &mut SceneFrameOutputBatch,
    platform_now_ms: f64,
    present: impl FnOnce() -> Result<(), E>,
) -> Result<(), CanvasFrameCommitError<E>> {
    use CanvasFrameCommitError::{Pending, Refused, Superseded, Surface};
    let invalid = || Refused(CanvasSceneAdmission::Invalid);
    if outputs.failed() {
        return Err(invalid());
    }
    if outputs.is_empty() {
        return present().map_err(Surface);
    }
    let documents = outputs.prepared_documents_mut::<CanvasMountedFrameEffects>().ok_or_else(invalid)?;
    let mut updates = CanvasSceneUpdates::default();
    for document in documents {
        for update in document.and_then(CanvasMountedFrameEffects::prepared_updates).ok_or_else(invalid)? {
            updates.push(update.ok_or_else(invalid)?).map_err(Refused)?;
        }
    }

    match accept_canvas_scene_frame(&mut updates, platform_now_ms, present) {
        CanvasSceneAcceptance::Pending => Err(Pending),
        CanvasSceneAcceptance::Refused(CanvasSceneAdmission::Stale) => Err(Superseded),
        CanvasSceneAcceptance::Refused(fault) => Err(Refused(fault)),
        CanvasSceneAcceptance::Surface(error) => Err(Surface(error)),
        CanvasSceneAcceptance::Accepted => Ok(()),
    }
}
