//! 🧊️ STL → CAD object: one faceted solid in the live kernel.

use crate::CadImportedObject;

/// 🧊️ Imports an ASCII or binary STL payload as one faceted solid.
pub fn deserialize_objects(bytes: &[u8]) -> Option<Vec<CadImportedObject>> {
    crate::import_objects::stl_objects(bytes)
}
