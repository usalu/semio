//! 🖍️ Dispatches a qualified shape in the held child and returns its single parent-owned edit.

use super::page_drawing::PageDrawingGesture;
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_value::retained_clone::RetainedCloneRef;
use semio_plugin::app::child_editor::read::ChildEditorRead;
use semio_plugin::app::child_read::command::OriginalChildEditorCommandAuthority;
use semio_plugin::{AppOperationContext, Fault};
use semio_s_artifact_draw_drawing_editor::{DrawingChildShapeCommand, DrawingInstanceOperationOwner};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;

pub(super) enum PageDrawingGestureAdvance {
    Pending,
    Complete { mutation: Option<DrawingMutation>, preview_changed: bool },
}

fn mutation_count_is_valid(release: bool, rows: usize, paged: bool) -> bool {
    !paged && (rows == 0 || release && rows == 1)
}

/// 🧾️ Moves a qualified Drawing leaf into the parent command's child preparation.
pub(super) fn dispatch_page_drawing_gesture(
    shape: PageDrawingGesture<'_>,
    window_id: &str,
    read: &ChildEditorRead<'_, DrawingSnapshot>,
    command: RetainedCloneRef<'_, DrawingChildShapeCommand>,
    authority: &OriginalChildEditorCommandAuthority,
    operation: &AppOperationContext,
    cx: &mut StepContext<'_>,
) -> Result<PageDrawingGestureAdvance, OriginalTurnFailure> {
    let release = matches!(command.get(), DrawingChildShapeCommand::Release { world: Some(_) });
    let outcome = shape.owner.with_mut::<DrawingInstanceOperationOwner, _>(|drawing| {
        let before = drawing.has_child_shape_in_window(window_id);
        let outcome = drawing.dispatch_child_shape(window_id, shape.utility, read, command, authority, operation, cx)?;
        Ok((outcome, before || drawing.has_child_shape_in_window(window_id)))
    })?;
    let (Some(mut output), preview_changed) = outcome else { return Ok(PageDrawingGestureAdvance::Pending); };
    if !mutation_count_is_valid(release, output.artifact_mutations.len(), output.artifact_mutation_pages.is_some()) {
        return Err(Fault::from("layout.page-drawing.unexpected-shape-emission").into());
    }
    Ok(PageDrawingGestureAdvance::Complete { mutation: output.artifact_mutations.pop(), preview_changed })
}

#[cfg(test)]
#[test]
fn page_shape_emits_at_most_one_leaf_on_release() {
    let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("../../🧪️tests/🔬️unit/page-drawing-gesture-emission.json")).unwrap();
    for row in rows {
        let accepted = mutation_count_is_valid(
            row["release"].as_bool().unwrap(),
            row["rows"].as_u64().unwrap() as usize,
            row["paged"].as_bool().unwrap(),
        );
        assert_eq!(accepted, row["accepted"].as_bool().unwrap(), "{row}");
    }
}
