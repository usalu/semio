//! 🔺️ Triangulated CAD model → binary STL through stdio's mesh → STL serializer.

use semio_plugin::ArtifactSerializer;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::stl::v_ascii::any::SemioMeshToStl;
use semio_s_artifact_stdio_stl::standards::v_ascii::engine::encode_stl_binary;

/// 📤️ The binary STL file bytes of `mesh`.
pub fn serialize_mesh(mesh: &SemioMeshSnapshot) -> Option<Vec<u8>> {
    Some(encode_stl_binary(&::semio_framework_async::poll::resolve_ready(SemioMeshToStl::serialize(mesh)).ok()?))
}
