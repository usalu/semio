//! ↩️ `change-manufacturer-id` — undo restores BASE's manufacturer identifier.

use crate::change_manufacturer_id::mutation::ChangeManufacturerId;
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;

//#region 🔖️Inverse
pub fn inverse<Op>(_payload: &ChangeManufacturerId, base: &Iso16757Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_manufacturer_id::mutation::ChangeManufacturerId> {
    Ok((|| {
    vec![Op::from(ChangeManufacturerId { new_id: base.catalogue.manufacturer.id.clone() })]

    })())
}
//#endregion 🔖️Inverse
