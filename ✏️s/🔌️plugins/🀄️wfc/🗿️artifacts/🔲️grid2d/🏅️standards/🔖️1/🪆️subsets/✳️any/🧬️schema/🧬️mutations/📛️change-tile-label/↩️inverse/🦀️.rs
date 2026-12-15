//! ↩️ Inverse for `ChangeTileLabel` — restores the base label (empty when the tile is gone).

use crate::schema::snapshot::Grid2dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::change_tile_label::change_tile_label;

pub fn inverse<Op>(payload: &super::ChangeTileLabel, base: &Grid2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_tile_label::ChangeTileLabel>,
{
    Ok(match base.tiles.iter().find(|tile| tile.id == payload.id) {
        Some(tile) => vec![change_tile_label(payload.id.clone(), tile.label.clone())],
        None => Vec::new(),
    })
}
