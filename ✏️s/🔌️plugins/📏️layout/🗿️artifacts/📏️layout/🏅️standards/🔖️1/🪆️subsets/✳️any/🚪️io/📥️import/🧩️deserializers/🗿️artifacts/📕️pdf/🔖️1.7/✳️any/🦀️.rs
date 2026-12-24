//! 📕️ Reads a PDF into editable layout pages.
use crate::interchange::{InterchangeControl,InterchangeResult,PendingDrawingSource};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;

/// 📥️ The document with the drawings its pages own.
pub fn import(bytes: &[u8], name: &str, control: &mut InterchangeControl<'_>, drawing_sources: &mut Vec<PendingDrawingSource>) -> Result<InterchangeResult<LayoutSnapshot>, String> { crate::interchange::pdf::import(bytes, name, control, drawing_sources) }
