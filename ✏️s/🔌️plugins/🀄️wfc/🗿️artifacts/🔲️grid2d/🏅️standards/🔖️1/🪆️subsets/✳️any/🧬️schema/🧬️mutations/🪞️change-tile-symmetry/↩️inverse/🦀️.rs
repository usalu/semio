//! ↩️ Inverse for `ChangeTileSymmetry` — restores the base class (empty when the tile is gone).

use crate::schema::snapshot::Grid2dSnapshot;
use crate::standards::v1::subsets::any::schema::mutations::change_tile_symmetry::change_tile_symmetry;

pub fn inverse<Op>(payload: &super::ChangeTileSymmetry, base: &Grid2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_tile_symmetry::ChangeTileSymmetry>,
{
    Ok(match base.tiles.iter().find(|tile| tile.id == payload.id) {
        Some(tile) => vec![change_tile_symmetry(payload.id.clone(), tile.symmetry)],
        None => Vec::new(),
    })
}
