//! 📷️ Rasterizes layout pages to PNG through the stdio drawing writer.
use crate::interchange::InterchangeResult;
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;

/// 📤️ The file bytes with what the format cannot hold.
pub fn export(doc: &LayoutSnapshot) -> Result<InterchangeResult<Vec<u8>>, String> { crate::interchange::projection(doc, "png") }
