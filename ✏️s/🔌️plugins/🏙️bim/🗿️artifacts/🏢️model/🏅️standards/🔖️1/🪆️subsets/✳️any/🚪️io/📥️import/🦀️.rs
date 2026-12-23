//! 📥️ Foreign formats read into the BIM model: one leaf per source dialect, each a `Deserializer<ModelSnapshot>`.

#[path = "🧩️deserializers/🗿️artifacts/🧾️json/🔖️rfc8259/✳️any/🦀️.rs"]
pub mod json_model;

use semio_s_artifact_bim_model_ifc_2::standards::v1::subsets::any::io::import::ifc::{import_ifc2x3, import_ifc4};
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;

/// 📂️ The model of a file a person picked, IFC (2x3, 4, 4x3) or the model JSON, with a note per item that was not taken over.
pub fn read_model_file(text: &str) -> Result<(ModelSnapshot, Vec<String>), String> {
    let head = text.trim_start_matches('\u{feff}').trim_start();
    if !head.starts_with("ISO-10303-21") {
        return json_model::import_json(text).map(|model| (model, Vec::new()));
    }
    let header: String = head.chars().take(4096).collect();
    if header.contains("IFC2X3") {
        import_ifc2x3(head.as_bytes())
    } else {
        import_ifc4(head.as_bytes())
    }
}
