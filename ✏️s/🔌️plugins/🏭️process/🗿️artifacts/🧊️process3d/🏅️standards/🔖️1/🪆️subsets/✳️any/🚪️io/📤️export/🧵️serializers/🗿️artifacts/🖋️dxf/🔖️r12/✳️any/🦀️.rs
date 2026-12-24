//! 📤️ process3d -> dxf: the evaluated mesh through the semio mesh dxf codec.

use semio_s_artifact_process_process3d_model::snapshot::ProcessWorkingScene;
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;

/// 📤️ The DXF file of the workpiece at the cursor; `None` when nothing remains.
pub fn serialize_model(scene: &ProcessWorkingScene, resolved_up_to: Option<usize>) -> Result<Option<Vec<u8>>, String> {
    crate::exchange::evaluated_mesh(scene, resolved_up_to)?.map(|mesh| semio_s_artifact_stdio_semio_mesh_export::encode_mesh(&mesh, SemioMeshFormat::Dxf)).transpose()
}
