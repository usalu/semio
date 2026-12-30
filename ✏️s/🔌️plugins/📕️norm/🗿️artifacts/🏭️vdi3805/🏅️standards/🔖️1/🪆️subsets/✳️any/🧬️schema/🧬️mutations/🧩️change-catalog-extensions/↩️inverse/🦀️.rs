//! ↩️ `change-catalog-extensions` — undo restores the extension fields the catalogue had.

use crate::change_catalog_extensions::ChangeCatalogExtensions;
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;

pub fn inverse<Op>(_payload: &ChangeCatalogExtensions, base: &Vdi3805Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<ChangeCatalogExtensions> {
    Ok(vec![Op::from(ChangeCatalogExtensions { new_extensions: base.catalog.extensions.clone() })])
}
