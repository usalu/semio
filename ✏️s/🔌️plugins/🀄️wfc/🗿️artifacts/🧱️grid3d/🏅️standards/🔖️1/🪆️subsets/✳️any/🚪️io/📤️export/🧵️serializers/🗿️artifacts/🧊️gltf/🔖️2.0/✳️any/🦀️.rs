//! 🔺️ grid3d → `s.stdio.gltf@2.0` through the semio mesh subset's writer, as JSON glTF or binary GLB.
use semio_plugin::ArtifactSerializer;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::io::export::encode_glb;
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::gltf::v2_0::any::SemioMeshToGltf;

pub fn serialize_bytes(mesh: &SemioMeshSnapshot) -> Result<Vec<u8>, String> {
    semio_s_artifact_stdio_semio_mesh_export::encode_mesh(mesh, SemioMeshFormat::Gltf)
}

pub fn serialize_glb_bytes(mesh: &SemioMeshSnapshot) -> Result<Vec<u8>, String> {
    encode_glb(&semio_framework_async::poll::resolve_ready(SemioMeshToGltf::serialize(mesh)).map_err(|error| error.to_string())?)
}
