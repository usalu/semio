//! 🧊️ Triangulated CAD model → glTF 2.0 and GLB; the caller hands over a Y-up mesh.

use semio_plugin::ArtifactSerializer;
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::gltf::v2_0::any::SemioMeshToGltf;

/// 📤️ The glTF JSON file bytes of `mesh`.
pub fn serialize_mesh(mesh: &SemioMeshSnapshot) -> Option<Vec<u8>> {
    semio_s_artifact_stdio_semio_mesh_export::encode_mesh(mesh, SemioMeshFormat::Gltf).ok()
}

/// 📦️ The binary GLB container of `mesh`.
pub fn serialize_mesh_binary(mesh: &SemioMeshSnapshot) -> Option<Vec<u8>> {
    let document = ::semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(mesh)).ok()?;
    semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb(&document).ok()
}
