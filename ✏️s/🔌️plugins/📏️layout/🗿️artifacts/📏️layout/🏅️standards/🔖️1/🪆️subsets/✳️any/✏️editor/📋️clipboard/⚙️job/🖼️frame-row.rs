//! 🖼️ Projects a selected original Layout frame into the existing funded row encoder.
use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_pack_json::ArtifactCanonicalJsonTree;
use semio_framework_value::{ValueError, retained_clone::RetainedCloneRef};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;
use semio_s_artifact_layout_layout_clipboard_wire::row_wire::BorrowedRowEncoder;

/// 🔗️ Binds the exact original page and frame without cloning or retaining a document borrow.
pub fn bind_frame(source: RetainedCloneRef<'_, LayoutSnapshot>, page: usize, frame: usize, row: &mut BorrowedRowEncoder, cx: &mut StepContext<'_>) -> Result<bool, OriginalTurnFailure> {
    let page = source.try_project(page, |snapshot| snapshot.pages.get(page).ok_or_else(|| ValueError::invariant("Clipboard original page disappeared")))?;
    let frame = page.try_project(frame, |page| page.frames.get(frame).map(|row| row as &dyn ArtifactCanonicalJsonTree).ok_or_else(|| ValueError::invariant("Clipboard original frame disappeared")))?;
    row.bind(frame, cx)
}

#[cfg(test)]
#[path = "🧪️frame-row.rs"]
mod tests;
