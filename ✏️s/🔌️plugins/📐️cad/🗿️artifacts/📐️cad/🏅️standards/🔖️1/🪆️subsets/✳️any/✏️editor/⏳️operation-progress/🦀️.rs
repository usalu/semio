//! ⏳️ Operation progress and exact cancellation controls above the CAD world windows. See [`super`].

use super::*;
use semio_plugin::plugin_app_close_prelude::{column, BuiltNode};
use semio_plugin::{ArtifactOperationProgress, Buildable, HasBase, HasChildren, PluginAssemblyError};
use semio_plugin::app::HasStackLayout;
use semio_s_artifact_cad_cad_commands::preview_result::PREVIEW_RESULT_ACTION;
use semio_s_artifact_cad_cad_kit::CAD_PLAY_CONTROLLER_ID;

/// ⏳️ The operations one world window shows controls for: the ones it started, and the ones no window started in the Shape
/// window. The live preview of a running tool is left out: its progress is a line of the tool's own panel.
pub fn cad_operations_for_window(operations: &[ArtifactOperationProgress], window_id: Option<&str>, body_key: &str) -> Vec<ArtifactOperationProgress> {
    operations
        .iter()
        .filter(|operation| operation.tool_id != PREVIEW_RESULT_ACTION)
        .filter(|operation| match operation.window_id.as_deref() {
            Some(owner) => Some(owner) == window_id,
            None => body_key == shape::BODY_KEY,
        })
        .cloned()
        .collect()
}

/// 📶️ The world window body: `node` in one column that always stands, with the localized progress and Cancel controls of
/// the operations its window shows above it while any runs. The surface keeps its key and its parents, so a viewport is
/// never torn down because an operation started or ended.
pub(crate) fn with_operation_progress(node: BuiltNode, body_key: &str, operations: &[ArtifactOperationProgress], window_id: Option<&str>, locale: semio_ui_locale::Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    fn refused<E>(_: E) -> PluginAssemblyError {
        PluginAssemblyError::new("ui.fixed-capacity", "cad progress container admission failed")
    }
    let running = cad_operations_for_window(operations, window_id, body_key);
    let body = column().grow(true).try_id(format!("{body_key}.with-progress")).map_err(refused)?;
    let mut rows = Vec::with_capacity(2);
    if !running.is_empty() {
        rows.push(semio_plugin::app::operation_progress::operation_progress_controls(&running, CAD_PLAY_CONTROLLER_ID, locale)?);
    }
    rows.push(node);
    let body = body.try_children(rows);
    body.map_err(refused)?.try_build().map_err(refused)
}
