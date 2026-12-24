//! 📐️ Writes layout pages as STEP AP214.
use crate::interchange::{InterchangeControl,InterchangeResult};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;

/// 📤️ The file bytes with what the format cannot hold.
pub fn export(doc: &LayoutSnapshot, control: &mut InterchangeControl<'_>) -> Result<InterchangeResult<Vec<u8>>, String> { crate::interchange::step::export(doc, control) }
