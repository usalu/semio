//! 🖊️ DWG → CAD: the faces of each layer become one object on a layer of the same name.

use crate::CadImportedObject;
use semio_framework_value::DslValue;
use semio_s_artifact_stdio_semio_mesh::io::SemioMeshFormat;

/// 🖊️ Imports the faces of each DWG layer as one solid on a layer of the same name.
pub fn deserialize_objects(bytes: &[u8]) -> Option<Vec<CadImportedObject>> {
    crate::import_objects::mesh_file_objects(bytes, SemioMeshFormat::Dwg, "object-dwg")
}

/// 🖊️ Reads a `.dwg` with stdio's DWG reader into a whole CAD document.
pub fn deserialize_document(bytes: &[u8]) -> Result<DslValue, String> {
    semio_s_artifact_stdio_dwg_read::standards::v_ac1024::subsets::any::io::import::dwg_from_bytes(bytes).and_then(|drawing| crate::cad_document_from_dwg(&drawing))
}
