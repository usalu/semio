/// 📮 Attempts one slot's accepted Canvas deadline without removing a refused alarm.
fn adopt_scene_camera_alarm(
    slot: usize,
    grant: semio_framework_job::RetainedCloneGrant,
) -> Option<semio_framework_job::RetainedCloneProgress> {
    use crate::canvas_frame_acceptance::{try_scene_state, with_retiring_host};
    with_retiring_host(|retiring| {
        try_scene_state(|cell| {
            let mut states = cell.try_borrow_mut().ok()?;
            let entry = states.slots.get_mut(slot)?.as_mut()?;
            let deadline = entry.value.pending_canvas_camera_deadline?;
            let owner = entry.value.canvas_camera_owner.as_ref()?;
            if !deadline.is_finite() || owner.host_id != entry.id || retiring == Some(owner.host_id.as_str()) { return None; }
            let result = try_camera_deadlines(|cell| {
                let mut deadlines = cell.try_borrow_mut().ok()?;
                queue_accepted_canvas_camera(&mut deadlines, owner, deadline, grant).ok()
            }).flatten()?;
            entry.value.pending_canvas_camera_deadline = None;
            Some(result)
        }).flatten()
    }).flatten()
}

impl SceneCameraDispatchCursor {
    /// 🔄 Finds at most one pending fixed scene slot after the deadline snapshot has drained.
    fn adopt_scene_camera_alarm_step(&mut self, grant: semio_framework_job::RetainedCloneGrant) -> (SceneCameraDispatchStep, semio_framework_job::RetainedCloneProgress) {
        use semio_framework_job::RetainedCloneProgress;
        if self.adoption_scan == crate::element_contracts::SCENE_SURFACE_CAPACITY { return (SceneCameraDispatchStep::Complete, RetainedCloneProgress::default()); }
        let copied = std::mem::size_of::<usize>() + std::mem::size_of::<Option<f64>>();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 || grant.maximum_copy_bytes < copied { return (SceneCameraDispatchStep::Pending, RetainedCloneProgress::default()); }
        let next = crate::canvas_frame_acceptance::try_scene_state(|cell| {
            cell.try_borrow().ok().map(|states| states.slots.iter().enumerate().skip(self.adoption_scan)
                .find(|(_, entry)| entry.as_ref().is_some_and(|entry| entry.value.pending_canvas_camera_deadline.is_some())).map(|(index, _)| index))
        }).flatten();
        let Some(Some(slot)) = next else {
            self.adoption_scan = crate::element_contracts::SCENE_SURFACE_CAPACITY;
            return (SceneCameraDispatchStep::Complete, RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() });
        };
        self.adoption_scan = slot + 1;
        if grant.maximum_depth < 2 {
            return (SceneCameraDispatchStep::Pending, RetainedCloneProgress { copied_items: 1, copied_bytes: copied, ..Default::default() });
        }
        let child = semio_framework_job::RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - copied, maximum_depth: grant.maximum_depth - 1, ..grant };
        let adopted = adopt_scene_camera_alarm(slot, child).unwrap_or_default();
        (SceneCameraDispatchStep::Pending, RetainedCloneProgress {
            copied_items: 1,
            copied_bytes: adopted.copied_bytes + copied,
            retained_capacity_bytes: adopted.retained_capacity_bytes,
            released_bytes: adopted.released_bytes,
        })
    }
}

/// ⏰ Returns the earliest scene or directory camera wake; a busy owner retries shortly.
pub fn next_canvas_camera_wake_ms(now_ms: f64) -> Option<f64> {
    let retry = now_ms + 16.0;
    let scene_due = crate::canvas_frame_acceptance::try_scene_state(|cell| {
        cell.try_borrow().ok().map(|states| {
            states.slots.iter().flatten().filter_map(|entry| entry.value.pending_canvas_camera_deadline)
                .fold(None, |current: Option<f64>, due| Some(match current { Some(old) if !old.is_finite() => old, Some(_) if !due.is_finite() => due, Some(old) => old.min(due), None => due }))
        })
    }).flatten();
    let Some(scene_due) = scene_due else { return Some(retry) };
    let directory_due = try_camera_deadlines(|cell| cell.try_borrow().ok().map(|directory| directory.next_deadline_ms())).flatten();
    let Some(directory_due) = directory_due else { return Some(retry) };
    [scene_due, directory_due].into_iter().flatten().map(|due| if due.is_finite() && due > now_ms { due } else { retry }).reduce(f64::min)
}
