//! 🧊️ OBJ → CAD objects: one faceted solid per object or group.

use crate::CadImportedObject;

/// 🧊️ Imports an OBJ payload as one named faceted solid per `o`/`g` part.
pub fn deserialize_objects(text: &str) -> Option<Vec<CadImportedObject>> {
    crate::import_objects::obj_objects(text)
}
