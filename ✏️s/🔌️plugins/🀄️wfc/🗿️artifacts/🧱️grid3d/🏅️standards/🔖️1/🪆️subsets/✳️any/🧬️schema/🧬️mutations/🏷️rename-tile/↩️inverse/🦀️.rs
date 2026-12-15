//! ↩️ Inverse for `RenameTile` — the rename back to the old id (empty when the tile is gone).

use crate::schema::snapshot::*;
use crate::standards::v1::subsets::any::schema::mutations::rename_tile::rename_tile;

pub fn inverse<Op>(payload: &super::RenameTile, base: &Grid3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::rename_tile::RenameTile>,
{
    Ok(match tile_index(base, &payload.id) {
        Some(_) => vec![rename_tile(payload.new_id.clone(), payload.id.clone())],
        None => Vec::new(),
    })
}
