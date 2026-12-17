/// 🕒️ Settles the original Canvas identity 120 ms after its latest mutation.
pub fn schedule_scene_camera_dispatch(host_id: &str, surface_id: &str) {
    let result = SCENE_STATE.with(|states| {
        let states = states.borrow();
        let owner = states.get(host_id).and_then(|state| state.canvas_camera_owner.as_ref());
        SCENE_CAMERA_DISPATCH_DEADLINES_MS.with(|cell| {
            let mut deadlines = cell.borrow_mut();
            let grant = deadlines.received_grant()?;
            let at = crate::host_base::app_now_ms() + 120.0;
            match owner {
                Some(owner) => queue_scene_camera_deadline(&mut deadlines, owner, host_id, surface_id, at, grant),
                None => deadlines.schedule([host_id, surface_id, "", "", "", ""], None, at, grant),
            }
        })
    });
    if result.is_err() { SCENE_CAMERA_DISPATCH_FAULT.with(|fault| *fault.borrow_mut() = Some("scene camera deadline credits exceeded")); }
}

type CameraDeadlines = crate::camera_storage::DirectoryOwner<Option<SceneCameraOwnerMetadata>>;

fn queue_scene_camera_deadline(
    deadlines: &mut CameraDeadlines,
    owner: &crate::element_contracts::ScenePointerTarget,
    host_id: &str,
    surface_id: &str,
    at_ms: f64,
    grant: semio_framework_job::RetainedCloneGrant,
) -> Result<semio_framework_job::RetainedCloneProgress, semio_framework_value::ValueError> {
    let key = match &owner.key {
        semio_ui_retained_tree::tree::NodeKey::Explicit(key) => key.as_str(),
        semio_ui_retained_tree::tree::NodeKey::Positional(_, _) => "",
    };
    deadlines.schedule(
        [host_id, surface_id, &owner.host_id, &owner.window_id, &owner.surface_id, key],
        Some(SceneCameraOwnerMetadata::from_owner(owner)),
        at_ms,
        grant,
    )
}

fn queue_accepted_canvas_camera(
    deadlines: &mut CameraDeadlines,
    owner: &crate::element_contracts::ScenePointerTarget,
    at_ms: f64,
    grant: semio_framework_job::RetainedCloneGrant,
) -> Result<semio_framework_job::RetainedCloneProgress, semio_framework_value::ValueError> {
    if deadlines.get(&owner.host_id).is_some_and(|record| {
        !record.processed && record.at_ms >= at_ms
            && record.text(1) == owner.surface_id && camera_owner_matches(record, owner)
    }) {
        return Ok(Default::default());
    }
    let installed = deadlines.received_grant()?;
    queue_scene_camera_deadline(deadlines, owner, &owner.host_id, &owner.surface_id, at_ms, intersect_camera_grants(grant, installed))
}

#[cfg(not(target_arch = "wasm32"))]
fn try_camera_deadlines<R>(visit: impl FnOnce(&std::cell::RefCell<CameraDeadlines>) -> R) -> Option<R> {
    SCENE_CAMERA_DISPATCH_DEADLINES_MS.try_with(visit)
}

#[cfg(target_arch = "wasm32")]
fn try_camera_deadlines<R>(visit: impl FnOnce(&std::cell::RefCell<CameraDeadlines>) -> R) -> Option<R> {
    SCENE_CAMERA_DISPATCH_DEADLINES_MS.try_with(visit).ok()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AcceptedCanvasCameraDispatch {
    Pending,
    Complete,
    Superseded,
}

/// 📮 Enqueues an accepted camera change under the caller's grant and exact current scene identity.
pub fn dispatch_accepted_canvas_camera_step(
    update: &mut crate::CanvasSceneUpdate,
    platform_accepted_at_ms: f64,
    grant: semio_framework_job::RetainedCloneGrant,
) -> Result<(AcceptedCanvasCameraDispatch, semio_framework_job::RetainedCloneProgress), semio_framework_value::ValueError> {
    use crate::canvas_frame_acceptance::{try_scene_state, with_retiring_host};
    use AcceptedCanvasCameraDispatch::{Complete, Pending, Superseded};
    if !update.dispatch_pending {
        return Ok((Complete, Default::default()));
    }
    let at_ms = platform_accepted_at_ms + 120.0;
    if !at_ms.is_finite() {
        return Err(semio_framework_value::ValueError::literal(
            semio_framework_value::ValueRefusalKind::InvariantViolated,
            "accepted camera dispatch requires a finite platform timestamp",
        ));
    }
    let owner = &update.owner;
    let result = with_retiring_host(|retiring| {
        if retiring == Some(owner.host_id.as_str()) {
            return Some(Ok((Superseded, Default::default())));
        }
        try_scene_state(|cell| {
            let states = cell.try_borrow().ok()?;
            let current = states.get(&owner.host_id).and_then(|state| {
                (state.canvas_framing_revision == update.revision)
                    .then_some(state.canvas_camera_owner.as_ref()).flatten()
            });
            let Some(current) = current.filter(|current| current.same_component_host(owner)) else {
                return Some(Ok((Superseded, Default::default())));
            };
            try_camera_deadlines(|cell| {
                let mut deadlines = cell.try_borrow_mut().ok()?;
                Some(queue_accepted_canvas_camera(&mut deadlines, current, at_ms, grant)
                    .map(|progress| (Complete, progress)))
            }).flatten()
        }).flatten()
    }).flatten().unwrap_or_else(|| Ok((Pending, Default::default())))?;
    if result.0 != Pending {
        update.dispatch_pending = false;
    }
    Ok(result)
}
