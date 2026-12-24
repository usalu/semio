//! 📚️ Reads an IDML package into a layout.
use crate::interchange::{InterchangeControl,InterchangeResult};
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;

/// 📥️ The editable document.
pub fn import(bytes: &[u8], name: &str, control: &mut InterchangeControl<'_>) -> Result<InterchangeResult<LayoutSnapshot>, String> { crate::interchange::idml::import(bytes, name, control) }
