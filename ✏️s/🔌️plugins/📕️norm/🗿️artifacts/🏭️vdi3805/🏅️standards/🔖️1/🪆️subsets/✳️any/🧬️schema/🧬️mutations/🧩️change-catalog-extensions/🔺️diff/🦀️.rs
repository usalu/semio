//! 🔺️ `change-catalog-extensions` — sparse diff construction.

use crate::change_catalog_extensions::ChangeCatalogExtensions;
use semio_s_artifact_norm_vdi3805_diff::Vdi3805Diff;
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;

pub fn diff(payload: &ChangeCatalogExtensions, base: &Vdi3805Snapshot) -> protocol::MutationOutcome<Vdi3805Diff> {
    if base.catalog.extensions == payload.new_extensions {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The catalogue already has these extension fields.");
    }
    protocol::MutationOutcome::new(Vdi3805Diff { catalog_extensions: Some(payload.new_extensions.clone()), ..Default::default() })
}
