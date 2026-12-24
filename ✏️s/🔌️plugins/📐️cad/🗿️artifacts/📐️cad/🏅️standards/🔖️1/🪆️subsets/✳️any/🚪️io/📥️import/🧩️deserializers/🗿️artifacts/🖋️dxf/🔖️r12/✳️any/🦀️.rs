//! 🧊️ DXF 3D faces → CAD objects: stdio's mesh reader, one faceted solid per layer.

use crate::CadImportedObject;
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;

/// 🧊️ Imports the faces of each DXF layer as one solid on a layer of the same name.
pub fn deserialize_objects(bytes: &[u8]) -> Option<Vec<CadImportedObject>> {
    crate::import_objects::mesh_file_objects(bytes, SemioMeshFormat::Dxf, "object-dxf")
}
