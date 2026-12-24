//! 📥️ process3d <- dwg: polyface meshes and 3D faces become the stock; other entities are reported.

use crate::exchange::{Process3dImportError, Process3dLoss, Process3dStock};
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_dwg_geometry::standards::v_ac1024::subsets::any::schema::geometry::dwg_mesh_rows;
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::dwg::v_ac1024::any::SemioMeshFromDwg;

/// 📥️ The stock of a DWG file.
pub fn deserialize_model(bytes: &[u8]) -> Result<Process3dStock, Process3dImportError> {
    let invalid = |cause: String| Process3dImportError::InvalidData(cause);
    let drawing = semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::decode_dwg(bytes).map_err(invalid)?;
    let skipped = drawing.drawing.to_native().map_err(invalid)?.entities.iter().filter(|entity| dwg_mesh_rows(&entity.geometry).1.is_empty()).count();
    let mesh = semio_framework_async::poll::resolve_ready(SemioMeshFromDwg::deserialize(&drawing)).map_err(|error| invalid(error.to_string()))?;
    let losses = (skipped > 0).then(|| Process3dLoss::new("process3d.media.loss.entities", vec![("count", skipped.to_string()), ("kinds", "DWG".into())]));
    crate::exchange::mesh_stock(&mesh, None, losses.into_iter().collect())
}
