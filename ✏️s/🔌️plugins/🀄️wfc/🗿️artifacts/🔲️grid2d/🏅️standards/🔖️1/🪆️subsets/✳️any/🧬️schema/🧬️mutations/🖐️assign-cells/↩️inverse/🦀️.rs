//! ↩️ Inverse for `AssignCells` — one `assign-cells` carrying the previous hand state of every cell the step changes.

use crate::schema::snapshot::{Grid2dSnapshot, WfcCellAssignment2d};
use crate::standards::v1::subsets::any::schema::mutations::assign_cells::assign_cells;

pub fn inverse<Op>(payload: &super::AssignCells, base: &Grid2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::assign_cells::AssignCells>,
{
    let states = super::hand_states(base);
    let tiles: std::collections::HashSet<&str> = base.tiles.iter().map(|tile| tile.id.as_str()).collect();
    let masked: std::collections::HashSet<(u32, u32)> = base.masked.iter().map(|cell| (cell.x, cell.y)).collect();
    let previous: Vec<WfcCellAssignment2d> = payload
        .cells
        .iter()
        .filter_map(|cell| super::applicable(base, &tiles, &masked, cell))
        .filter_map(|cell| {
            let cell = &cell;
            let wanted = super::normalized(cell);
            let held = states.get(&(cell.x, cell.y)).cloned().unwrap_or(WfcCellAssignment2d { x: cell.x, y: cell.y, ..Default::default() });
            let was = held.masked == Some(true);
            let changed = held.pinned != wanted.pinned || held.allowed != wanted.allowed || wanted.masked.is_some_and(|masked| masked != was);
            changed.then(|| WfcCellAssignment2d { masked: wanted.masked.map(|_| was), ..held })
        })
        .collect();
    Ok(if previous.is_empty() { Vec::new() } else { vec![assign_cells(previous)] })
}
