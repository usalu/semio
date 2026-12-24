//! 📥️ process3d <- gltf / glb: the semio mesh glTF deserializer, then a solid or a display-only stock.

use crate::exchange::{Process3dImportError, Process3dLoss, Process3dStock};
use semio_plugin::ArtifactDeserializer;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::import::{decode_glb, parse_gltf_document};
use semio_s_artifact_stdio_semio_mesh_import::deserializers::artifacts::gltf::v2_0::any::SemioMeshFromGltf;

/// 📥️ The stock of a `.glb` or `.gltf` file.
pub fn deserialize_model(bytes: &[u8]) -> Result<Process3dStock, Process3dImportError> {
    let invalid = |cause: String| Process3dImportError::InvalidData(cause);
    let binary = bytes.starts_with(b"glTF");
    let gltf = if binary { decode_glb(bytes) } else { parse_gltf_document(bytes) }.map_err(invalid)?;
    let placed = gltf.document.nodes.iter().any(|node| node.matrix.is_some() || node.translation.is_some() || node.rotation.is_some() || node.scale.is_some());
    let mesh = semio_framework_async::poll::resolve_ready(SemioMeshFromGltf::deserialize(&gltf)).map_err(|error| invalid(error.to_string()))?;
    let losses = placed.then(|| Process3dLoss::new("process3d.media.loss.placements", Vec::new()));
    crate::exchange::mesh_stock(&mesh, binary.then_some(bytes), losses.into_iter().collect())
}
