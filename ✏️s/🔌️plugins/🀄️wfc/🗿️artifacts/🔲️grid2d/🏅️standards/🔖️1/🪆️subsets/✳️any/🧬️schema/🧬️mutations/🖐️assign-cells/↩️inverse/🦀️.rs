//! ↩️ Inverse for `AssignCells` — one `assign-cells` carrying the previous hand state of every cell the step changes.

use crate::schema::snapshot::{Grid2dSnapshot, WfcCellAssignment2d};
use crate::standards::v1::subsets::any::schema::mutations::assign_cells::assign_cells;

pub fn inverse<Op>(payload: &super::AssignCells, base: &Grid2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::assign_cells::AssignCells>,
{
    let states = super::hand_states(base);
    let previous: Vec<WfcCellAssignment2d> = payload
        .cells
        .iter()
        .filter_map(|cell| {
            let held = states.get(&(cell.x, cell.y)).cloned().unwrap_or(WfcCellAssignment2d { x: cell.x, y: cell.y, pinned: None, allowed: Vec::new() });
            (held != super::normalized(cell)).then_some(held)
        })
        .collect();
    Ok(if previous.is_empty() { Vec::new() } else { vec![assign_cells(previous)] })
}
