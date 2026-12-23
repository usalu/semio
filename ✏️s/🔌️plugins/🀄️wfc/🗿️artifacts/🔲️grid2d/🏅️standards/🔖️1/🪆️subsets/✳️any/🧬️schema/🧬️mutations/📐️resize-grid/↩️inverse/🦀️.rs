//! ↩️ Inverse for `ResizeGrid` — restores the base extent first, then one `assign-cells` with every mask, pin and
//! restriction the shrink dropped, so the rows do not grow with the grid.

use crate::standards::v1::subsets::any::schema::mutations::assign_cells::{assign_cells, hand_states};
use crate::standards::v1::subsets::any::schema::mutations::resize_grid::resize_grid;
use crate::schema::snapshot::{Grid2dSnapshot, WfcCellAssignment2d};

pub fn inverse<Op>(payload: &super::ResizeGrid, base: &Grid2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::assign_cells::AssignCells> + From<crate::standards::v1::subsets::any::schema::mutations::resize_grid::ResizeGrid>,
{
    if base.width == payload.width && base.height == payload.height {
        return Ok(Vec::new());
    }
    let mut restore = vec![resize_grid(base.width, base.height)];
    let mut held: Vec<WfcCellAssignment2d> = hand_states(base).into_values().filter(|cell| cell.x >= payload.width || cell.y >= payload.height).collect();
    held.sort_by_key(|cell| (cell.y, cell.x));
    if !held.is_empty() {
        restore.push(assign_cells(held));
    }
    restore.reverse();
    Ok(restore)
}
