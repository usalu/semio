//! 🖐️ Replaces the hand state of many cells in one atomic step: pin, restrict, release, mask or unmask each one.

use crate::diff::Grid2dDiff;
use crate::schema::snapshot::{Grid2dSnapshot, WfcCellAssignment2d};
use protocol::{MutationKind, SemanticDescriptor};
use semio_framework_value_derive::{FromValue, ToValue};
use std::collections::{HashMap, HashSet};

//#region 🔖️AssignCells
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutation_leaf(contract = ::protocol)]
#[value(rename_all = "camelCase")]
pub struct AssignCells {
    pub cells: Vec<WfcCellAssignment2d>,
}

/// 🏗️ Builder — wraps the payload in its dispatch variant.
pub fn assign_cells<Op>(cells: Vec<WfcCellAssignment2d>) -> Op
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::assign_cells::AssignCells>,
{
    Op::from(AssignCells { cells })
}

/// 🩹️ What of an assignment `base` can still take, the same on every replica and in every replay: `None` for a cell outside the grid, for a pin whose tile is gone or whose cell is a hole,
/// and for a restriction none of whose tiles is left; deleted tiles leave a restriction that keeps others.
pub fn applicable(base: &Grid2dSnapshot, tiles: &HashSet<&str>, masked: &HashSet<(u32, u32)>, cell: &WfcCellAssignment2d) -> Option<WfcCellAssignment2d> {
    let inside = cell.x < base.width && cell.y < base.height;
    let pin_fits = cell.pinned.as_deref().is_none_or(|pin| tiles.contains(pin) && !cell.masked.unwrap_or_else(|| masked.contains(&(cell.x, cell.y))));
    let allowed: Vec<String> = cell.allowed.iter().filter(|tile| tiles.contains(tile.as_str())).cloned().collect();
    (inside && pin_fits && (cell.allowed.is_empty() || !allowed.is_empty())).then(|| WfcCellAssignment2d { allowed, ..cell.clone() })
}

/// 🧾️ The hand state every masked, pinned or restricted cell of `base` carries, keyed by `(x, y)`; `masked` is stated for holes only.
pub fn hand_states(base: &Grid2dSnapshot) -> HashMap<(u32, u32), WfcCellAssignment2d> {
    let mut states: HashMap<(u32, u32), WfcCellAssignment2d> = base.restricted.iter().map(|cell| ((cell.x, cell.y), WfcCellAssignment2d { x: cell.x, y: cell.y, allowed: cell.tile_ids.clone(), ..Default::default() })).collect();
    for cell in &base.pinned {
        states.entry((cell.x, cell.y)).or_insert_with(|| WfcCellAssignment2d { x: cell.x, y: cell.y, ..Default::default() }).pinned = Some(cell.tile_id.clone());
    }
    for cell in &base.masked {
        states.entry((cell.x, cell.y)).or_insert_with(|| WfcCellAssignment2d { x: cell.x, y: cell.y, ..Default::default() }).masked = Some(true);
    }
    states
}

/// 🧹️ The canonical form of an assignment: allowed tiles are ascending and duplicate free.
pub fn normalized(assignment: &WfcCellAssignment2d) -> WfcCellAssignment2d {
    let mut allowed = assignment.allowed.clone();
    allowed.sort_unstable();
    allowed.dedup();
    WfcCellAssignment2d { allowed, ..assignment.clone() }
}

impl<Op> MutationKind<Grid2dSnapshot, Op> for AssignCells
where
    Op: protocol::Mutation<Grid2dSnapshot, Diff = Grid2dDiff> + From<AssignCells>,
{
    const SEMANTICS: SemanticDescriptor = SemanticDescriptor { verb: "set", entity: "cells", kind: "assign-cells", record: "SetCells" };

    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native(&format!("Assign {} cell(s)", self.cells.len()), &format!("{} Zelle(n) belegen", self.cells.len()))
    }
    fn target(&self) -> Vec<String> {
        self.cells.iter().map(|cell| format!("{},{}", cell.x, cell.y)).collect()
    }
}

impl<Op> protocol::ColdMutationKind<Grid2dSnapshot, Op> for AssignCells
where
    Op: protocol::ColdMutation<Grid2dSnapshot, ReferenceDiff = Grid2dDiff> + From<AssignCells>,
{
    fn diff(&self, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
        super::diff::diff(self, base)
    }
    fn inverse(&self, base: &Grid2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
        super::inverse::inverse(self, base)
    }
}
//#endregion 🔖️AssignCells
