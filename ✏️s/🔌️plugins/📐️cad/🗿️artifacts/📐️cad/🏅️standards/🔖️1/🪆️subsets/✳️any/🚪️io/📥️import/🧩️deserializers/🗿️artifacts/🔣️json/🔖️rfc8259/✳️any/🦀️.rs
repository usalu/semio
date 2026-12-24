//! 📂️ Reads the CAD document record from `stdio.json`: the pane model and reference handles, not the models' own content.
use semio_s_artifact_cad_cad_model::snapshot::CadSnapshot;

//#region Deserialize
pub fn register() {}

pub fn deserialize_text(text: &str) -> Result<CadSnapshot, semio_framework_value::ValueError> {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject)
}
//#endregion Deserialize
