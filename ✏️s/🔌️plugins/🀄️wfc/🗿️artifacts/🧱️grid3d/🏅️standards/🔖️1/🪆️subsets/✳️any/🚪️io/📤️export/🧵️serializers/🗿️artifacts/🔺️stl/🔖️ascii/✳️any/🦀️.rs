//! 🔺️ grid3d → `s.stdio.stl@ascii` through the semio mesh subset's writer.
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;

pub fn serialize_bytes(mesh: &SemioMeshSnapshot) -> Result<Vec<u8>, String> {
    semio_s_artifact_stdio_semio_mesh_export::encode_mesh(mesh, SemioMeshFormat::Stl)
}
