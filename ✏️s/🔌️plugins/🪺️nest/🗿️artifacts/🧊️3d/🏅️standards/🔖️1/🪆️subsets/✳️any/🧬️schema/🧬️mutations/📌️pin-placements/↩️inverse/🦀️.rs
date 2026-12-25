//! ↩️ Exact inverse of `pin-placements`, listed in undo order.

use crate::schema::mutations::{is_key};
use crate::schema::mutations::unpin_placements::UnpinPlacements;
use crate::schema::snapshot::{Placement3d, PlacementKey};
use crate::schema::snapshot::Nest3dSnapshot;

pub fn inverse<Op>(payload: &super::PinPlacements, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::schema::mutations::pin_placements::PinPlacements> + From<crate::schema::mutations::unpin_placements::UnpinPlacements>,
{
    let keys: Vec<PlacementKey> = base.placements.iter().filter(|row| row.pinned != true && payload.keys.iter().any(|key| is_key(row, key))).map(Placement3d::placement_key).collect();
    Ok(if keys.is_empty() { Vec::new() } else { vec![UnpinPlacements { keys }.into()] })
}
