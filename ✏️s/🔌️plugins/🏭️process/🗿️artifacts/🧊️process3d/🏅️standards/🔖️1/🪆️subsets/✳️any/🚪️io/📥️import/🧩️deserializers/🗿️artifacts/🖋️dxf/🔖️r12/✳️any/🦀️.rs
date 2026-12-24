//! 📥️ process3d <- dxf: the surfaces of the drawing become the stock; entities without a surface are reported.

use crate::exchange::{Process3dImportError, Process3dLoss, Process3dStock};
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::dxf::v_r12::any::{dxf_skipped_entities, SemioMeshFromDxf};

/// 📥️ The stock of a DXF file.
pub fn deserialize_model(bytes: &[u8]) -> Result<Process3dStock, Process3dImportError> {
    let invalid = |cause: String| Process3dImportError::InvalidData(cause);
    let text = std::str::from_utf8(bytes).map_err(|error| invalid(error.to_string()))?;
    let drawing = semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::parse_dxf_document(text).map_err(invalid)?;
    let skipped = dxf_skipped_entities(&drawing);
    let mesh = semio_framework_async::poll::resolve_ready(SemioMeshFromDxf::deserialize(&drawing)).map_err(|error| invalid(error.to_string()))?;
    crate::exchange::mesh_stock(&mesh, None, Process3dLoss::skipped_entities(skipped).into_iter().collect())
}
