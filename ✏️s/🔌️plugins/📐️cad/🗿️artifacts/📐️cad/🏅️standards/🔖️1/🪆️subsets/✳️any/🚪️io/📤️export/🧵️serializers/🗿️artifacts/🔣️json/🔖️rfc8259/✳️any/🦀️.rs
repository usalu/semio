//! 💾️ Writes the CAD document record as `stdio.json`: the pane model and reference handles, not the models' own content (the
//! editor's JSON export carries those as `spatial.modelspace`).
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;

//#region Serialize
pub fn register() {}

pub fn serialize_text(from: &CadSnapshot) -> Result<String, semio_framework_value::ValueError> {
    Ok(semio_framework_pack_json::to_json_string(from))
}
//#endregion Serialize
