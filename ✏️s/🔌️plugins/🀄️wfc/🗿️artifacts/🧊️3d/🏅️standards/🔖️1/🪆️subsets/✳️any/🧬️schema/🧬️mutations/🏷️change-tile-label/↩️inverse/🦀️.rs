//! ↩️ Inverse for `ChangeTileLabel` — restores the tile's BASE label (missing id ⇒ empty).

use crate::standards::v1::subsets::any::schema::mutations::change_tile_label::change_tile_label;
use crate::schema::snapshot::Wfc3dSnapshot;

pub fn inverse<Op>(payload: &super::ChangeTileLabel, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::change_tile_label::ChangeTileLabel>,
{
    let Some(tile) = base.tiles.iter().find(|tile| tile.id == payload.id) else {
        return Ok(Vec::new());
    };
    Ok(vec![change_tile_label(tile.id.clone(), tile.label.clone())])
}
