//! ↩️ Inverse for `ResizeGrid` — restores the base extent first, then every masked cell the shrink cascaded away,
//! then one `assign-cells` with the pins and restrictions it dropped.

use crate::standards::v1::subsets::any::schema::mutations::assign_cells::{assign_cells, hand_states};
use crate::standards::v1::subsets::any::schema::mutations::mask_cell::mask_cell;
use crate::standards::v1::subsets::any::schema::mutations::resize_grid::resize_grid;
use crate::schema::snapshot::{Grid2dSnapshot, WfcCellAssignment2d};

pub fn inverse<Op>(payload: &super::ResizeGrid, base: &Grid2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::assign_cells::AssignCells> + From<crate::standards::v1::subsets::any::schema::mutations::mask_cell::MaskCell> + From<crate::standards::v1::subsets::any::schema::mutations::resize_grid::ResizeGrid>,
{
    if base.width == payload.width && base.height == payload.height {
        return Ok(Vec::new());
    }
    let outside = |x: u32, y: u32| x >= payload.width || y >= payload.height;
    let mut restore = vec![resize_grid(base.width, base.height)];
    restore.extend(base.masked.iter().filter(|cell| outside(cell.x, cell.y)).map(|cell| mask_cell(cell.x, cell.y)));
    let mut held: Vec<WfcCellAssignment2d> = hand_states(base).into_values().filter(|cell| outside(cell.x, cell.y)).collect();
    held.sort_by_key(|cell| (cell.y, cell.x));
    if !held.is_empty() {
        restore.push(assign_cells(held));
    }
    restore.reverse();
    Ok(restore)
}
