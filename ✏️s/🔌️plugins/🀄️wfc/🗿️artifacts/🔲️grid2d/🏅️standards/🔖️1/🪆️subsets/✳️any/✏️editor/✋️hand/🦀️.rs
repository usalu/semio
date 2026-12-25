//! ✋️ Collapse by hand: what the selection, the pointer and the keyboard turn into. Every document change is one `assign-cells` tool transaction, so a batch is one undo step; selection moves are interaction writes and never touch the document.

use crate::editor::grid2d::cells::{self, CellDomain, Hand};
use crate::editor::grid2d::modes::edit::windows::{grid, preview};
use crate::editor::grid2d::modes::edit::tools::fill::Grid2dFillPayload;
use crate::editor::grid2d::window::{effective_camera, Grid2dWindowConfig};
use crate::editor::grid2d::board;
use crate::mutations::assign_cells;
use crate::standards::v1::subsets::any::schema::mutations::assign_cells::applicable;
use crate::schema::snapshot::{Grid2dSnapshot, WfcCellAssignment2d, WfcDirection2d};
use crate::Grid2dMutation;
use semio_plugin::{Emit, Fault, InteractionWrite};

/// 👆️ A release this close to its press, in surface pixels, is a click rather than a marquee.
const CLICK_TRAVEL: f64 = 4.0;

//#region 🔖️Situation
/// 🧭️ What a command reads beside the document: the framework selection and the solve the preview pane shows.
#[derive(Default)]
pub struct Situation<'a> {
    pub selection: Option<&'a protocol::DomainSelection>,
    pub solve_json: &'a str,
    pub run: Option<Grid2dFillPayload>,
    pub revision: Option<[u8; 32]>,
    /// 🏃️ The fill run that is not over yet: its app instance, its number and its state.
    pub live: Option<(u32, u64, semio_framework_tool_run::ToolRunState)>,
    /// 🪪️ The app instance a run started by this command belongs to.
    pub instance: u32,
}

impl Situation<'_> {
    pub fn ids(&self) -> &[String] {
        self.selection.map_or(&[], |selection| selection.ids.as_slice())
    }

    pub fn cells(&self, document: &Grid2dSnapshot) -> Vec<(u32, u32)> {
        cells::selected_cells(document, self.ids())
    }

    /// ⌨️ The cell the keyboard moves from: the one selected last.
    pub fn cursor(&self, document: &Grid2dSnapshot) -> Option<(u32, u32)> {
        self.ids().iter().rev().filter_map(|id| cells::parse_cell_id(id)).find(|(x, y)| *x < document.width && *y < document.height)
    }
}

/// 🖱️ One `canvasPointerUp`, in the surface's CSS pixels; a press without a local drag starts where it ends.
#[derive(Clone, Copy, Debug)]
pub struct PointerUp {
    pub start: (f64, f64),
    pub end: (f64, f64),
    pub size: (f64, f64),
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}
//#endregion 🔖️Situation

fn refusal(code: &'static str) -> Fault {
    Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), code)
}

/// 🧾️ The one-step tool transaction of `leaves`, scoped by `verb`; no leaf leaves no trace.
fn transaction(verb: &str, seed: &str, leaves: Vec<Grid2dMutation>) -> Emit<Grid2dMutation> {
    Emit::tool_once(crate::editor::grid2d::Grid2dEditor::TOOL_APP_ID, verb, seed, leaves)
}

/// 🕹️ A write of `cells` into the `cell` domain under `merge`.
pub fn select(cells: impl IntoIterator<Item = (u32, u32)>, merge: protocol::MergeMode) -> Emit<Grid2dMutation> {
    let mut write = InteractionWrite::replace(cells::DOMAIN, cells::GRANULARITY_CELL, cells.into_iter().map(|(x, y)| cells::cell_id(x, y)));
    write.merge = merge;
    Emit { interaction_writes: vec![write], ..Default::default() }
}

//#region 🔖️Assignments
/// 🧮️ The assignments that change something.
pub fn changes(document: &Grid2dSnapshot, assignments: Vec<WfcCellAssignment2d>) -> Vec<WfcCellAssignment2d> {
    let hand = Hand::of(document);
    assignments
        .into_iter()
        .filter(|cell| {
            let key = (cell.x, cell.y);
            let restricted = hand.restricted.get(&key).copied().unwrap_or_default();
            hand.pinned.get(&key).copied() != cell.pinned.as_deref() || restricted != cell.allowed.as_slice() || cell.masked.is_some_and(|masked| masked != hand.masked.contains(&key))
        })
        .collect()
}

/// 🚧️ Refuses the whole command when a cell cannot take its assignment as written; the mutation itself only skips such cells on replay.
pub fn assignable(document: &Grid2dSnapshot, assignments: Vec<WfcCellAssignment2d>) -> Result<Vec<WfcCellAssignment2d>, Fault> {
    let tiles = document.tiles.iter().map(|tile| tile.id.as_str()).collect();
    let holes = Hand::of(document).masked;
    let refused = assignments
        .iter()
        .filter(|cell| {
            let excluded = cell.pinned.as_ref().is_some_and(|pin| !cell.allowed.is_empty() && !cell.allowed.contains(pin));
            excluded || applicable(document, &tiles, &holes, cell).as_ref() != Some(*cell)
        })
        .count();
    if refused > 0 {
        return Err(refusal("wfc.grid2d.cell.unassignable").with_param("count", refused.to_string()));
    }
    Ok(assignments)
}

/// 🚧️ Refuses a single-cell command whose cell cannot take it; the mutation itself only skips such a cell on replay.
pub fn strict(document: &Grid2dSnapshot, mutation: Grid2dMutation) -> Result<Grid2dMutation, Fault> {
    let inside = |x: u32, y: u32| x < document.width && y < document.height;
    let hand = Hand::of(document);
    let outside = || refusal("wfc.grid2d.cell.unassignable").with_param("count", "1".to_string());
    match &mutation {
        Grid2dMutation::PinCell(cell) => {
            let allowed = hand.restricted.get(&(cell.x, cell.y)).copied().unwrap_or_default().to_vec();
            assignable(document, vec![WfcCellAssignment2d { x: cell.x, y: cell.y, pinned: Some(cell.tile_id.clone()), allowed, masked: None }])?;
        }
        Grid2dMutation::UnpinCell(cell) if !hand.pinned.contains_key(&(cell.x, cell.y)) => return Err(refusal("wfc.grid2d.cell.not-pinned")),
        Grid2dMutation::UnmaskCell(cell) if !hand.masked.contains(&(cell.x, cell.y)) => return Err(refusal("wfc.grid2d.cell.not-masked")),
        Grid2dMutation::MaskCell(cell) if !inside(cell.x, cell.y) => return Err(outside()),
        _ => {}
    }
    Ok(mutation)
}

/// 🧩️ One `assign-cells` of the assignments that change something.
fn assign(document: &Grid2dSnapshot, verb: &str, seed: &str, assignments: Vec<WfcCellAssignment2d>) -> Emit<Grid2dMutation> {
    let changed = changes(document, assignments);
    transaction(verb, seed, if changed.is_empty() { Vec::new() } else { vec![assign_cells(changed)] })
}

fn unmasked(document: &Grid2dSnapshot, cells: &[(u32, u32)]) -> Vec<(u32, u32)> {
    let masked = Hand::of(document).masked;
    cells.iter().copied().filter(|cell| !masked.contains(cell)).collect()
}

fn known_tile(document: &Grid2dSnapshot, tile: &str) -> Result<(), Fault> {
    document.tiles.iter().any(|candidate| candidate.id == tile).then_some(()).ok_or_else(|| refusal("wfc.grid2d.tile.unknown"))
}

/// 📌️ Assignments pinning each `(x, y, tile)` beside the restriction the cell holds; a tile the restriction excludes is refused.
fn pinned(document: &Grid2dSnapshot, pins: impl IntoIterator<Item = (u32, u32, String)>) -> Result<Vec<WfcCellAssignment2d>, Fault> {
    let restricted = Hand::of(document).restricted;
    let mut excluded = 0usize;
    let assignments = pins
        .into_iter()
        .map(|(x, y, tile)| {
            let allowed = restricted.get(&(x, y)).copied().unwrap_or_default();
            excluded += usize::from(!allowed.is_empty() && !allowed.contains(&tile));
            WfcCellAssignment2d { x, y, pinned: Some(tile), allowed: allowed.to_vec(), masked: None }
        })
        .collect();
    if excluded > 0 {
        return Err(refusal("wfc.grid2d.cell.tile-excluded").with_param("count", excluded.to_string()));
    }
    Ok(assignments)
}

/// 📌️ Fully collapses `cells` to `tile`.
pub fn pin(document: &Grid2dSnapshot, cells: &[(u32, u32)], tile: &str, seed: &str) -> Result<Emit<Grid2dMutation>, Fault> {
    Ok(assign(document, "pin-cells", seed, pinning(document, cells, tile)?))
}

/// 📌️ What [`pin`] assigns to every unmasked cell.
pub fn pinning(document: &Grid2dSnapshot, cells: &[(u32, u32)], tile: &str) -> Result<Vec<WfcCellAssignment2d>, Fault> {
    known_tile(document, tile)?;
    pinned(document, unmasked(document, cells).into_iter().map(|(x, y)| (x, y, tile.to_string())))
}

/// ☑️ Toggles `tile` as a candidate: out of every cell when all of them allow it, else into those that lack it. A cell allowing every tile is released, one allowing none is refused.
pub fn restrict(document: &Grid2dSnapshot, cells: &[(u32, u32)], tile: &str, seed: &str) -> Result<Emit<Grid2dMutation>, Fault> {
    Ok(assign(document, "restrict-cells", seed, restriction(document, cells, tile)?))
}

/// ☑️ What [`restrict`] assigns to every unmasked cell.
pub fn restriction(document: &Grid2dSnapshot, cells: &[(u32, u32)], tile: &str) -> Result<Vec<WfcCellAssignment2d>, Fault> {
    known_tile(document, tile)?;
    let hand = Hand::of(document);
    let allows = |cell: &(u32, u32), candidate: &str| match (hand.pinned.get(cell), hand.restricted.get(cell)) {
        (Some(pinned), _) => *pinned == candidate,
        (None, Some(allowed)) => allowed.iter().any(|id| id == candidate),
        (None, None) => true,
    };
    let targets = unmasked(document, cells);
    let remove = targets.iter().all(|cell| allows(cell, tile));
    let mut assignments = Vec::with_capacity(targets.len());
    for cell in &targets {
        let allowed: Vec<String> = document.tiles.iter().filter(|candidate| if candidate.id == tile { !remove } else { allows(cell, &candidate.id) }).map(|candidate| candidate.id.clone()).collect();
        if allowed.is_empty() {
            return Err(refusal("wfc.grid2d.cell.no-candidate"));
        }
        let allowed = if allowed.len() == document.tiles.len() { Vec::new() } else { allowed };
        assignments.push(WfcCellAssignment2d { x: cell.0, y: cell.1, pinned: None, allowed, masked: None });
    }
    Ok(assignments)
}

/// 🔓️ Removes pins and restrictions from `cells`.
pub fn release(document: &Grid2dSnapshot, cells: &[(u32, u32)], seed: &str) -> Emit<Grid2dMutation> {
    let assignments = cells.iter().map(|&(x, y)| WfcCellAssignment2d { x, y, ..Default::default() }).collect();
    assign(document, "release-cells", seed, assignments)
}

/// 🕳️ Masks every cell of the selection, or unmasks them when all are already holes; a new hole loses its pin and keeps its restriction.
pub fn toggle_mask(document: &Grid2dSnapshot, cells: &[(u32, u32)], seed: &str) -> Emit<Grid2dMutation> {
    let hand = Hand::of(document);
    let open = unmasked(document, cells);
    let mask = !open.is_empty();
    let targets = if mask { open } else { cells.to_vec() };
    let assignments = targets
        .into_iter()
        .map(|(x, y)| WfcCellAssignment2d { x, y, pinned: hand.pinned.get(&(x, y)).filter(|_| !mask).map(|tile| (*tile).to_string()), allowed: hand.restricted.get(&(x, y)).copied().unwrap_or_default().to_vec(), masked: Some(mask) })
        .collect();
    assign(document, "toggle-mask-cells", seed, assignments)
}

/// 💾️ Pins the shown assignment, of the selection when there is one, else of every cell.
pub fn keep(document: &Grid2dSnapshot, situation: &Situation<'_>, seed: &str) -> Result<Emit<Grid2dMutation>, Fault> {
    let commit = preview::paint_commit_from_payload(document, situation.solve_json, situation.run.clone(), situation.revision).filter(|commit| !commit.assignments.is_empty()).ok_or_else(|| refusal("wfc.grid2d.solve.none"))?;
    let selected: std::collections::HashSet<(u32, u32)> = situation.cells(document).into_iter().collect();
    let masked = Hand::of(document).masked;
    let assignments = pinned(document, commit.assignments.into_iter().filter(|(x, y, _)| !masked.contains(&(*x, *y)) && (selected.is_empty() || selected.contains(&(*x, *y)))))?;
    Ok(assign(document, "keep-preview", seed, assignments))
}

/// 🎯️ The row-major indices a scoped collapse of the selection observes.
pub fn scope(document: &Grid2dSnapshot, situation: &Situation<'_>) -> Result<Vec<u32>, Fault> {
    let scope: Vec<u32> = unmasked(document, &situation.cells(document)).into_iter().map(|(x, y)| y * document.width + x).collect();
    if scope.is_empty() {
        return Err(refusal("wfc.grid2d.selection.empty"));
    }
    Ok(scope)
}
//#endregion 🔖️Assignments

//#region 🔖️Keyboard
/// ⌨️ Moves the cursor one cell; `extend` keeps what is selected and appends the cell reached.
pub fn step(document: &Grid2dSnapshot, situation: &Situation<'_>, direction: WfcDirection2d, extend: bool) -> Emit<Grid2dMutation> {
    let next = situation.cursor(document).map_or((0, 0), |cursor| cells::moved(document, cursor, direction));
    let mut kept = if extend { situation.cells(document) } else { Vec::new() };
    kept.retain(|cell| *cell != next);
    kept.push(next);
    select(kept, protocol::MergeMode::Replace)
}

pub fn select_all(document: &Grid2dSnapshot) -> Emit<Grid2dMutation> {
    select((0..document.height).flat_map(|y| (0..document.width).map(move |x| (x, y))), protocol::MergeMode::Replace)
}

/// 🔢️ Pins the `slot`-th candidate of the cursor cell, counted from one, on the whole selection.
pub fn pin_candidate(document: &Grid2dSnapshot, situation: &Situation<'_>, slot: u32, seed: &str) -> Result<Emit<Grid2dMutation>, Fault> {
    let cells = situation.cells(document);
    let Some((x, y)) = situation.cursor(document) else { return Err(refusal("wfc.grid2d.selection.empty")) };
    let consistent = cells::consistent(document);
    let candidates = consistent.domains.get((y * document.width + x) as usize).filter(|domain| domain.count > 1).map_or_else(|| CellDomain::full(document.tiles.len()), Clone::clone);
    let tile = slot.checked_sub(1).and_then(|index| candidates.tiles.get(index as usize)).and_then(|tile| document.tiles.get(*tile as usize)).ok_or_else(|| refusal("wfc.grid2d.tile.unknown"))?;
    pin(document, &cells, &tile.id, seed)
}
//#endregion 🔖️Keyboard

//#region 🔖️Pointer
/// 🖱️ What a release on either pane does under `select`: a drag selects a rectangle, a click a cell, and a click on a candidate of an already selected cell pins it (`alt` toggles it instead) on the whole selection.
pub fn pointer_up(document: &Grid2dSnapshot, config: &Grid2dWindowConfig, on_preview: bool, up: PointerUp, situation: &Situation<'_>, seed: &str) -> Result<Emit<Grid2dMutation>, Fault> {
    let world = |point: (f64, f64)| grid::world_at(document, config, point.0, point.1, up.size.0, up.size.1);
    let (Some(from), Some(to)) = (world(up.start), world(up.end)) else { return Ok(Emit::default()) };
    let merge = match (up.shift, up.ctrl) {
        (true, true) => protocol::MergeMode::Invertive,
        (true, false) => protocol::MergeMode::Additive,
        (false, true) => protocol::MergeMode::Subtractive,
        (false, false) => protocol::MergeMode::Replace,
    };
    if (up.end.0 - up.start.0).hypot(up.end.1 - up.start.1) >= CLICK_TRAVEL {
        return Ok(select(cells::cells_in_rect(document, from, to), merge));
    }
    let Some(cell) = grid::cell_at(document, config, up.end.0, up.end.1, up.size.0, up.size.1) else {
        return Ok(if matches!(merge, protocol::MergeMode::Replace) { select([], merge) } else { Emit::default() });
    };
    let selected = situation.cells(document);
    if selected.contains(&cell) && !up.shift && !up.ctrl {
        let domains = if on_preview { preview::board_state(document, situation.solve_json, situation.run.as_ref(), situation.revision).0 } else { cells::consistent(document).domains.clone() };
        let (_, _, zoom) = effective_camera(document, config);
        if let Some((_, tile)) = board::candidate_at(document, &domains, zoom, to).filter(|(hit, _)| *hit == cell) {
            if let Some(tile) = document.tiles.get(tile as usize) {
                return if up.alt { restrict(document, &selected, &tile.id, seed) } else { pin(document, &selected, &tile.id, seed) };
            }
        }
    }
    Ok(select([cell], merge))
}
//#endregion 🔖️Pointer

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
