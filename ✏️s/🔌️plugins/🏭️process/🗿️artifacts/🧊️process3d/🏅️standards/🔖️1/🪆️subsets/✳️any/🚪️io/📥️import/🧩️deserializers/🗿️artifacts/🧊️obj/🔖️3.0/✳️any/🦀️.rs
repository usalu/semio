//! 📥️ process3d <- obj: the semio mesh obj codec, then a solid or a display-only stock.

use crate::exchange::{Process3dImportError, Process3dStock};
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;

/// 📥️ The stock of a OBJ file.
pub fn deserialize_model(bytes: &[u8]) -> Result<Process3dStock, Process3dImportError> {
    let mesh = semio_s_artifact_stdio_semio_mesh_import::decode_mesh(bytes, SemioMeshFormat::Obj).map_err(Process3dImportError::InvalidData)?;
    crate::exchange::mesh_stock(&mesh, None, Vec::new())
}
