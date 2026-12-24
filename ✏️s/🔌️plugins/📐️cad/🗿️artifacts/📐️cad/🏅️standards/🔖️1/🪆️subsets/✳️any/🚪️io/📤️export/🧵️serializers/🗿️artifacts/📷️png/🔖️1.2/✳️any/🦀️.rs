//! 🧵️ Triangulated CAD model → PNG (rendered picture) through stdio's mesh writer.

use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;
use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;

/// 📤️ The PNG file bytes of `mesh`.
pub fn serialize_mesh(mesh: &SemioMeshSnapshot) -> Option<Vec<u8>> {
    semio_s_artifact_stdio_semio_mesh_export::encode_mesh(mesh, SemioMeshFormat::Png).ok()
}
