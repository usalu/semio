//! 🧊️ glTF and GLB → CAD objects: one per node that draws a mesh, placed by the node tree and turned from glTF's Y-up to the model's Z-up.

use crate::CadImportedObject;

/// 🧊️ Imports a glTF or GLB payload as named, coloured faceted solids labelled `kind`.
pub fn deserialize_objects(kind: &str, bytes: &[u8]) -> Option<Vec<CadImportedObject>> {
    crate::import_objects::gltf_objects(bytes, kind)
}
