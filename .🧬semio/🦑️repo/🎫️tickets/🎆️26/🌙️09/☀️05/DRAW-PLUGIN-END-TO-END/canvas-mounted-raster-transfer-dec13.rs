
use semio_renderer_wgpu_scene_canvas2d::CanvasRasterRequests;

/// 🪪 Names the exact scene whose request collector the outer frame owns.
pub struct CanvasMountedRasterLease {
    input_candidate: u64,
    document: usize,
    scene: usize,
    hit: StagedHitReservation,
}

pub enum CanvasMountedRasterTake {
    Pending,
    Complete,
    Requests {
        owner: CanvasMountedRasterLease,
        collector: CanvasRasterRequests,
        progress: RetainedCloneProgress,
    },
}

/// 📦 Moves one original request collector to the enclosing frame preparation owner.
pub fn take_mounted_canvas_raster_requests(
    outputs: &mut SceneFrameOutputBatch,
    input_candidate: u64,
    grant: RetainedCloneGrant,
) -> Result<CanvasMountedRasterTake, CanvasSceneAdmission> {
    use CanvasMountedRasterTake::{Complete, Pending, Requests};
    if outputs.failed() { return Err(CanvasSceneAdmission::Invalid); }
    if outputs.is_empty() { return Ok(Complete); }
    if input_candidate == 0 { return Err(CanvasSceneAdmission::Invalid); }
    let documents = outputs.prepared_documents_mut::<CanvasMountedFrameEffects>().ok_or(CanvasSceneAdmission::Invalid)?;
    for (document_index, document) in documents.enumerate() {
        let document = document.ok_or(CanvasSceneAdmission::Invalid)?;
        if !document.prepared || document.failed || document.closing {
            return Err(CanvasSceneAdmission::Invalid);
        }
        for (scene_index, payload) in document.slots[..document.len].iter_mut().enumerate() {
            let payload = payload.as_mut().ok_or(CanvasSceneAdmission::Invalid)?;
            if !payload.pending_rasters() { continue; }
            let hit = payload.staged_hit().ok_or(CanvasSceneAdmission::Invalid)?;
            let bytes = std::mem::size_of::<CanvasRasterRequests>() + std::mem::size_of::<CanvasMountedRasterLease>();
            let demand = RetainedCloneGrant {
                maximum_items: 1, maximum_copy_bytes: bytes, maximum_depth: 1, ..Default::default()
            };
            if !covers(grant, demand) { return Ok(Pending); }
            let collector = payload.take_rasters().ok_or(CanvasSceneAdmission::Invalid)?;
            return Ok(Requests {
                owner: CanvasMountedRasterLease { input_candidate, document: document_index, scene: scene_index, hit },
                collector,
                progress: RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() },
            });
        }
    }
    Ok(Complete)
}

/// ✅ Releases the matching scene's presentation barrier after its rasters enter the frame input.
pub fn acknowledge_mounted_canvas_rasters(
    outputs: &mut SceneFrameOutputBatch,
    owner: &CanvasMountedRasterLease,
    input_candidate: u64,
    grant: RetainedCloneGrant,
) -> Result<Option<RetainedCloneProgress>, CanvasSceneAdmission> {
    if owner.input_candidate != input_candidate { return Err(CanvasSceneAdmission::Stale); }
    let mut documents = outputs.prepared_documents_mut::<CanvasMountedFrameEffects>().ok_or(CanvasSceneAdmission::Invalid)?;
    let document = documents.nth(owner.document).flatten().ok_or(CanvasSceneAdmission::Stale)?;
    if !document.prepared || document.failed || document.closing {
        return Err(CanvasSceneAdmission::Invalid);
    }
    let payload = document.slots.get_mut(owner.scene).and_then(Option::as_mut).ok_or(CanvasSceneAdmission::Stale)?;
    if payload.staged_hit() != Some(owner.hit) {
        return Err(CanvasSceneAdmission::Stale);
    }
    if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(None); }
    if !payload.acknowledge_rasters() {
        return Err(CanvasSceneAdmission::Invalid);
    }
    Ok(Some(RetainedCloneProgress { copied_items: 1, ..Default::default() }))
}
