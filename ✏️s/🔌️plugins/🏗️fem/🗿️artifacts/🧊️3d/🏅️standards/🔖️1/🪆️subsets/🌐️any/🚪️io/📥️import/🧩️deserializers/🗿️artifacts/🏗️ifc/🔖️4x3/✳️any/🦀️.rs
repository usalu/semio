//! 📥️ fem3d ← ifc: the model [`import_file`](crate::standards::v1::subsets::any::io::exchange::import_file) reads. The `io_mechanism` hop of this pair is
//! registered once, by stdio ifc's own domain exchange, so this subset declares no second entry for it.

use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;

/// 🏗️ The model of an analytical IFC4x3 text.
pub fn from_ifc_text(text: &str) -> Result<Fem3dSnapshot, String> {
    let empty = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::io::text::snapshot::empty_fem3d_snapshot();
    let imported = crate::standards::v1::subsets::any::io::exchange::import_file(&empty, "model.ifc", text.as_bytes());
    <Fem3dSnapshot as semio_framework_value::FromValue>::retire_decoded(empty);
    imported.map(|(model, _)| model).map_err(|notice| notice.text.en)
}
