//! ⏳️ Operation progress and exact cancellation controls above the CAD world windows. See [`super`].

use super::*;
use semio_plugin::plugin_app_close_prelude::{column, BuiltNode};
use semio_plugin::{ArtifactOperationProgress, Buildable, HasBase, HasChildren, PluginAssemblyError};
use semio_s_artifact_cad_cad_kit::CAD_PLAY_CONTROLLER_ID;

/// ⏳️ The operations one world window shows controls for: the ones it started, and the ones no window started in the Shape window.
pub fn cad_operations_for_window(operations: &[ArtifactOperationProgress], window_id: Option<&str>, body_key: &str) -> Vec<ArtifactOperationProgress> {
    operations.iter().filter(|operation| match operation.window_id.as_deref() { Some(owner) => Some(owner) == window_id, None => body_key == shape::BODY_KEY }).cloned().collect()
}

/// 📶️ `node` below the localized progress and Cancel controls of the operations its window shows; `node` itself when none runs.
pub(crate) fn with_operation_progress(node: BuiltNode, body_key: &str, operations: &[ArtifactOperationProgress], window_id: Option<&str>, locale: semio_ui_locale::Locale) -> semio_plugin::UiAssemblyResult<BuiltNode> {
    let running = cad_operations_for_window(operations, window_id, body_key);
    if running.is_empty() {
        return Ok(node);
    }
    fn refused<E>(_: E) -> PluginAssemblyError {
        PluginAssemblyError::new("ui.fixed-capacity", "cad progress container admission failed")
    }
    let progress = semio_plugin::app::operation_progress::operation_progress_controls(&running, CAD_PLAY_CONTROLLER_ID, locale)?;
    column().try_id(format!("{body_key}.with-progress")).map_err(refused)?.try_children([progress, node]).map_err(refused)?.try_build().map_err(refused)
}
