//! ↩️ Exact inverse of `set-placements`, listed in undo order.

use super::SetPlacements;
use crate::schema::snapshot::Nest3dSnapshot;

pub fn inverse<Op>(payload: &super::SetPlacements, base: &Nest3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::schema::mutations::set_placements::SetPlacements>,
{
    if crate::schema::mutations::admitted(base, &payload.placements).is_err() { return Ok(Vec::new()); }
    Ok(vec![SetPlacements { placements: base.placements.clone() }.into()])
}
