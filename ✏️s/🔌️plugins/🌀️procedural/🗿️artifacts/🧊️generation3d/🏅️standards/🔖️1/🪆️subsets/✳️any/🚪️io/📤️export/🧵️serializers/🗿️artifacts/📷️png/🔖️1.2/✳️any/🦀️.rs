//! 📷️ generation3d → `s.stdio.png`: the isometric picture of the evaluated surfaces, painted by the `s.stdio.semio` mesh bridge and written by the png codec.
use semio_plugin::ArtifactSerializer;
use semio_s_artifact_procedural_3d_mesh_bridge::io_error;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::png::v1_2::any::SemioMeshToPng;

pub fn serialize_mesh_bytes(mesh: &SemioMeshSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    let picture = ::semio_framework_async::poll::resolve_ready(SemioMeshToPng::serialize(mesh)).map_err(|error| io_error(format!("generation3d→png: {error}")))?;
    semio_s_artifact_stdio_png::standards::v1_2::subsets::any::io::encode_png(&picture).map_err(|error| io_error(format!("generation3d→png: {error}")))
}
