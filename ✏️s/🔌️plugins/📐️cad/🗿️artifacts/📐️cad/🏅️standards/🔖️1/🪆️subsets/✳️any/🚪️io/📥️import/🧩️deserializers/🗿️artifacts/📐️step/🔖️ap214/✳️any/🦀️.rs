//! 📐️ STEP AP214 → CAD objects: exact topology through the STEP owner's reader, one object per solid.

use crate::CadImportedObject;

/// 🧊️ Imports every solid of the exchange in metres, with its name, layer and colour.
pub fn deserialize_objects(text: &str) -> Option<Vec<CadImportedObject>> {
    crate::import_objects::step_objects(text)
}
