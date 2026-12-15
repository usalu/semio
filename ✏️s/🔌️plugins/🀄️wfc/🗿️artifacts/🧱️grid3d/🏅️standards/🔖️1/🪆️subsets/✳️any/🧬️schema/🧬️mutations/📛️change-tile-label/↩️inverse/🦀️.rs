//! ↩️ Inverse for `ChangeTileLabel` — restores the base label (empty when the tile is gone).

use crate::schema::snapshot::*;
use crate::standards::v1::subsets::any::schema::mutations::change_tile_label::change_tile_label;

pub fn inverse<Op>(payload: &super::ChangeTileLabel, base: &Grid3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_tile_label::ChangeTileLabel>,
{
    Ok(match tile_index(base, &payload.id) {
        Some(index) => vec![change_tile_label(payload.id.clone(), base.tiles[index].label.clone())],
        None => Vec::new(),
    })
}
