//! ↩️ Inverse for `RestrictSlot` — built from a real BASE lookup, so a target the base never held
//! yields an empty inverse (nothing to undo) rather than a fabricated one.

use crate::schema::snapshot::Wfc2dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::restrict_slot::restrict_slot;

pub fn inverse<Op>(payload: &super::RestrictSlot, base: &Wfc2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot>,
{
    Ok(base.slots.iter().filter(|slot| slot.id == payload.id).map(|slot| restrict_slot(payload.id.clone(), slot.allowed_tile_ids.clone())).collect())
}
