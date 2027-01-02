//! 🛟️ Paid rollback for cancelled retained Board selection commits.

use super::*;

/// 🧯️ Restores one identity of the original retained selection at a time after a cancelled commit.
pub(super) fn step_retained_selection_rollback(scene: &mut BoardSceneState, focus: &mut BoardFocusState, outbox: &mut BoardOutboxState, operation: &mut BoardPointerCommitOperation) -> bool {
    let Some(anchor) = operation.retained_selection_anchor.as_mut() else { return false; };
    if !operation.restoring_retained_selection {
        if let Some(id) = focus.selection.pop_first().or_else(|| focus.preselect.pop_first()) {
            scene.set_pointer_selection_flag(&id, false);
            return true;
        }
        if focus.preselect_removed.pop_first().is_some() || focus.selection_exit_highlight.pop_first().is_some() {
            return true;
        }
        if let Some(points) = focus.selection_screen_preview.take() {
            operation.retiring_overlay_points = points;
        }
        focus.selection_preview_crossing = false;
        if let Some((ids, gesture)) = outbox.last_select_emit_sig.take() {
            operation.retiring_signature_a = ids;
            operation.retiring_gestures[0] = gesture;
        }
        if let Some((ids, removed, gesture)) = outbox.last_preselect_emit_sig.take() {
            operation.retiring_signature_b = ids;
            operation.retiring_signature_c = removed;
            operation.retiring_gestures[1] = gesture;
        }
        operation.restoring_retained_selection = true;
        return true;
    }
    if let Some(id) = anchor.pop_first() {
        scene.set_pointer_selection_flag(&id, true);
        focus.selection.insert(id);
        return true;
    }
    operation.retained_selection_anchor = None;
    scene.bump_content_scene_generation();
    false
}
