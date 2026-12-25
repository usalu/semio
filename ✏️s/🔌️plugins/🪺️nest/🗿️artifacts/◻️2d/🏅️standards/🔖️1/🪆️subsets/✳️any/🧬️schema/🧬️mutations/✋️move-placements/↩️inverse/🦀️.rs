//! ↩️ Exact inverse of `move-placements`; empty when the mutation changes nothing.

use crate::standards::v1::subsets::any::schema::mutations::move_placements::MovePlacements;
use crate::standards::v1::subsets::any::schema::mutations::unplace_placements::UnplacePlacements;
use crate::schema::snapshot::placement as placement_of;
use crate::schema::snapshot::Nest2dSnapshot;

/// ↩️ The mutations that restore `base`, in application order.
pub fn inverse<Op>(payload: &super::MovePlacements, base: &Nest2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<MovePlacements> + From<UnplacePlacements>,
{
    if super::diff::successor(payload, base).map_or(true, |next| next == *base) {
        return Ok(Vec::new());
    }
    let mut moved = Vec::new();
    let mut added = Vec::new();
    for placement in &payload.placements {
        match placement_of(base, &placement.part_id, placement.copy) {
            Some(old) if old != placement => moved.push(old.clone()),
            Some(_) => {}
            None => added.push(placement.key()),
        }
    }
    let mut steps: Vec<Op> = Vec::new();
    if !moved.is_empty() {
        steps.push(MovePlacements { placements: moved }.into());
    }
    if !added.is_empty() {
        steps.push(UnplacePlacements { keys: added }.into());
    }
    Ok(steps)
}
