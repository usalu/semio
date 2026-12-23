//! ↩️ Inverse for `DeleteTile` — recreates the tile first, then every rule, then one `assign-cells` giving every
//! cell the delete unpinned or narrowed its hand state back, so the rows do not grow with the grid.

use crate::standards::v1::subsets::any::schema::mutations::assign_cells::{assign_cells, hand_states};
use crate::standards::v1::subsets::any::schema::mutations::create_rule::create_rule;
use crate::standards::v1::subsets::any::schema::mutations::create_tile::create_tile;
use crate::schema::snapshot::{Grid2dSnapshot, WfcCellAssignment2d};

pub fn inverse<Op>(payload: &super::DeleteTile, base: &Grid2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::assign_cells::AssignCells> + From<crate::standards::v1::subsets::any::schema::mutations::create_rule::CreateRule> + From<crate::standards::v1::subsets::any::schema::mutations::create_tile::CreateTile>,
{
    let Some(tile) = base.tiles.iter().find(|tile| tile.id == payload.id) else {
        return Ok(Vec::new());
    };
    let mut restore = vec![create_tile(tile.clone())];
    restore.extend(base.rules.iter().filter(|rule| rule.tile_a_id == payload.id || rule.tile_b_id == payload.id).map(|rule| create_rule(rule.clone())));
    let mut held: Vec<WfcCellAssignment2d> = hand_states(base).into_values().filter(|cell| cell.pinned.as_ref() == Some(&payload.id) || cell.allowed.contains(&payload.id)).collect();
    held.sort_by_key(|cell| (cell.y, cell.x));
    if !held.is_empty() {
        restore.push(assign_cells(held));
    }
    restore.reverse();
    Ok(restore)
}
