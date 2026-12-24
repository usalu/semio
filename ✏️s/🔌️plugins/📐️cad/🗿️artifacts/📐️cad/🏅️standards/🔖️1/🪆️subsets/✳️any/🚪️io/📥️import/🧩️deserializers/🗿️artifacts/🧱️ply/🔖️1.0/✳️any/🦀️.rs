//! 🧊️ PLY → CAD object: stdio's mesh reader, one faceted solid.

use crate::CadImportedObject;
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;

/// 🧊️ Imports a PLY payload as one faceted solid.
pub fn deserialize_objects(bytes: &[u8]) -> Option<Vec<CadImportedObject>> {
    crate::import_objects::mesh_file_objects(bytes, SemioMeshFormat::Ply, "object-ply")
}
