//! 🧾️ Serialize layout as RFC 8259 JSON text.
use semio_s_artifact_layout_layout_model::snapshot::LayoutSnapshot;

pub fn serialize_text(from: &LayoutSnapshot) -> Result<String, store::PackError> {
    Ok(semio_framework_pack_json::to_json_string(from))
}


/// 📤️ The file bytes of the native JSON document.
pub fn export(doc: &LayoutSnapshot) -> Result<crate::interchange::InterchangeResult<Vec<u8>>, String> {
    Ok(crate::interchange::InterchangeResult { value: serialize_text(doc).map_err(|error| error.to_string())?.into_bytes(), fidelity: "native", diagnostics: Vec::new() })
}
