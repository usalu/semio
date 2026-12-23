//! ↩️ Inverse for `RestrictSlot` — restores the slot's PRIOR restriction list.

use crate::schema::snapshot::Wfc3dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::restrict_slot::restrict_slot;

pub fn inverse<Op>(payload: &super::RestrictSlot, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot>,
{
    Ok(base.slots.iter().find(|slot| slot.id == payload.id).map(|slot| restrict_slot(slot.id.clone(), slot.restricted_tile_ids.clone())).into_iter().collect())
}
