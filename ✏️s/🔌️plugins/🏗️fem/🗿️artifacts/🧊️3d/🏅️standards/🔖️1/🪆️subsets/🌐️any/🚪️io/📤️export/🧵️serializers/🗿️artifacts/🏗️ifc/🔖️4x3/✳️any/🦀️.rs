//! 📤️ fem3d → ifc: the STEP text [`export_file`](crate::standards::v1::subsets::any::io::exchange::export_file) writes. The `io_mechanism` hop of this pair is
//! registered once, by stdio ifc's own domain exchange, so this subset declares no second entry for it.

use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;

/// 🏗️ The analytical IFC4x3 text of the unloaded model.
pub fn ifc_text(from: &Fem3dSnapshot) -> Result<String, String> {
    let file = crate::standards::v1::subsets::any::io::exchange::export_file(from, "ifc").map_err(|notice| notice.text.en)?;
    String::from_utf8(file.bytes).map_err(|error| error.to_string())
}
