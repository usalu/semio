//! 📤️ process3d -> gltf / glb: the evaluated mesh through the semio mesh glTF serializer.

use semio_plugin::ArtifactSerializer;
use semio_s_artifact_process_process3d_model::snapshot::ProcessWorkingScene;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::{encode_glb, serialize_gltf_document};
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::schema::snapshot::GltfSnapshot;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::gltf::v2_0::any::SemioMeshToGltf;

fn document(mesh: &SemioMeshSnapshot) -> Result<GltfSnapshot, String> {
    semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(mesh)).map_err(|error| error.to_string())
}

/// 📦️ `mesh` as one binary `.glb` container.
pub fn mesh_to_glb(mesh: &SemioMeshSnapshot) -> Result<Vec<u8>, String> {
    encode_glb(&document(mesh)?)
}

/// 📤️ The `.gltf` JSON file of the workpiece at the cursor; `None` when nothing remains.
pub fn serialize_gltf_model(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Option<Vec<u8>>, String> {
    crate::exchange::evaluated_mesh(scene, resolved_up_to)?.map(|mesh| Ok(serialize_gltf_document(&document(&mesh)?))).transpose()
}

/// 📤️ The `.glb` file of the workpiece at the cursor; `None` when nothing remains.
pub fn serialize_glb_model(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Option<Vec<u8>>, String> {
    crate::exchange::evaluated_mesh(scene, resolved_up_to)?.map(|mesh| mesh_to_glb(&mesh)).transpose()
}
