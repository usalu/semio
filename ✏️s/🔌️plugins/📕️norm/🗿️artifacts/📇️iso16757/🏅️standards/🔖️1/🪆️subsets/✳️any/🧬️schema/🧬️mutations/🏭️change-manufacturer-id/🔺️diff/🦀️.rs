//! 🔺️ `change-manufacturer-id` — sparse diff construction.

use crate::change_manufacturer_id::mutation::ChangeManufacturerId;
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_s_artifact_norm_iso16757_diff::Iso16757Diff;

//#region 🔖️Diff

pub fn diff(payload: &ChangeManufacturerId, base: &Iso16757Snapshot) -> protocol::MutationOutcome<Iso16757Diff> {
    if base.catalogue.manufacturer.id == payload.new_id {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Manufacturer already has that ID.");
    }
    protocol::MutationOutcome::new(Iso16757Diff { manufacturer_id: Some(payload.new_id.clone()), ..Default::default() })
}
