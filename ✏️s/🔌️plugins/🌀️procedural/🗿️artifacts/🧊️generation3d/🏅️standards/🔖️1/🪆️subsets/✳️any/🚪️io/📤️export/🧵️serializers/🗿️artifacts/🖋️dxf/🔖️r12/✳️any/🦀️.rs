//! 🖋️ generation3d → `s.stdio.dxf@r12`: one `3DFACE` per triangle on one layer per surface part, converted by the `s.stdio.semio` mesh bridge and printed by the dxf codec.
use semio_plugin::ArtifactSerializer;
use semio_s_artifact_procedural_3d_mesh_bridge::io_error;
use semio_s_artifact_stdio_dxf::standards::v_r12::subsets::any::io::text::snapshot::print_dxf_document;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
use semio_s_artifact_stdio_semio_mesh_export::serializers::artifacts::dxf::v_r12::any::SemioMeshToDxf;

pub fn serialize_mesh_bytes(mesh: &SemioMeshSnapshot) -> Result<Vec<u8>, semio_framework_diagnostic::TextError> {
    let drawing = ::semio_framework_async::poll::resolve_ready(SemioMeshToDxf::serialize(mesh)).map_err(|error| io_error(format!("generation3d→dxf: {error}")))?;
    Ok(print_dxf_document(&drawing).into_bytes())
}
