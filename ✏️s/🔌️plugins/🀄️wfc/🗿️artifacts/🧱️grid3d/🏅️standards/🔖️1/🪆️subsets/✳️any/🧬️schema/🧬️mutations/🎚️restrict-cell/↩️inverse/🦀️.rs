//! ↩️ Inverse for `RestrictCell`: the earlier restriction, or none.

use crate::standards::v1::subsets::any::schema::mutations::restrict_cell::restrict_cell;
use crate::standards::v1::subsets::any::schema::mutations::unrestrict_cell::unrestrict_cell;
use crate::schema::snapshot::*;

pub fn inverse<Op>(payload: &super::RestrictCell, base: &Grid3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::restrict_cell::RestrictCell> + From<crate::standards::v1::subsets::any::schema::mutations::unrestrict_cell::UnrestrictCell>,
{
    let cell = &payload.restricted;
    Ok(match restricted_index(base, cell.x, cell.y, cell.z) {
        Some(index) => vec![restrict_cell(base.restricted[index].clone())],
        None => vec![unrestrict_cell(cell.x, cell.y, cell.z)],
    })
}
