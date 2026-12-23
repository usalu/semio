//! 🎯️ The cell sets a selection names and the mutation batches the by-hand actions turn them into: pin, restrict, release, mask and keep, plus layer, column and neighbour expansion and the candidates a cell still supports.

use crate::standards::v1::subsets::any::schema::mutations::set_cell_pins;
use crate::mutations::{mask_cell, pin_cell, restrict_cell, unmask_cell, unpin_cell, unrestrict_cell};
use crate::schema::inferences::Grid3dAssignment;
use crate::schema::scene_internals::volume::{cell_index, CellState};
use crate::schema::snapshot::{cell_key, masked_index, pinned_index, restricted_index, Grid3dAxis, Grid3dCell, Grid3dPinnedCell, Grid3dRestrictedCell, Grid3dSnapshot};
use crate::Grid3dMutation;
use std::collections::BTreeSet;

/// 🧊️ A cell coordinate `(x, y, z)`.
pub type Cell = (u32, u32, u32);

/// 📏️ The most cells one batch action edits; a larger selection is refused instead of stalling the document.
pub const BATCH_CELL_LIMIT: usize = 2_048;

pub use crate::schema::scene_internals::volume::Layers;

/// 📐️ The grid extent along one axis.
pub fn extent(snapshot: &Grid3dSnapshot, axis: Grid3dAxis) -> u32 {
    match axis {
        Grid3dAxis::X => snapshot.width,
        Grid3dAxis::Y => snapshot.height,
        Grid3dAxis::Z => snapshot.depth,
    }
}

/// 🔑️ Reads a cell id `x:y:z` that lies inside the grid.
pub fn parse_cell(snapshot: &Grid3dSnapshot, id: &str) -> Option<Cell> {
    let mut parts = id.split(':');
    let cell = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    (parts.next().is_none() && cell.0 < snapshot.width && cell.1 < snapshot.height && cell.2 < snapshot.depth).then_some(cell)
}

/// 🔑️ The cell ids of a cell set, in set order.
pub fn ids(cells: &[Cell]) -> Vec<String> {
    cells.iter().map(|(x, y, z)| cell_key(*x, *y, *z)).collect()
}

fn ordered(cells: impl IntoIterator<Item = Cell>) -> Vec<Cell> {
    let mut cells: Vec<Cell> = cells.into_iter().collect::<BTreeSet<_>>().into_iter().collect();
    cells.sort_by_key(|(x, y, z)| (*z, *y, *x));
    cells
}

/// 🎯️ The visible cells the given ids name, in `z`, `y`, `x` order; other ids are ignored.
pub fn cells_of(snapshot: &Grid3dSnapshot, ids: &[String], layers: Layers) -> Vec<Cell> {
    ordered(ids.iter().filter_map(|id| parse_cell(snapshot, id)).filter(|cell| layers.shows(*cell)))
}

/// 🥞️ Every visible cell of the layers the anchors lie in, across `axis`.
pub fn layer_cells(snapshot: &Grid3dSnapshot, axis: Grid3dAxis, anchors: &[Cell], layers: Layers) -> Vec<Cell> {
    let at = |cell: &Cell| match axis {
        Grid3dAxis::X => cell.0,
        Grid3dAxis::Y => cell.1,
        Grid3dAxis::Z => cell.2,
    };
    let wanted: BTreeSet<u32> = anchors.iter().map(at).collect();
    let mut cells = Vec::new();
    for layer in wanted {
        let range = |other: Grid3dAxis| if other == axis { layer..layer + 1 } else { 0..extent(snapshot, other) };
        for z in range(Grid3dAxis::Z) {
            for y in range(Grid3dAxis::Y) {
                for x in range(Grid3dAxis::X) {
                    if layers.shows((x, y, z)) {
                        cells.push((x, y, z));
                    }
                }
            }
        }
    }
    ordered(cells)
}

/// 🏛️ Every visible cell of the columns running along `axis` through the anchors.
pub fn column_cells(snapshot: &Grid3dSnapshot, axis: Grid3dAxis, anchors: &[Cell], layers: Layers) -> Vec<Cell> {
    ordered(anchors.iter().flat_map(|&(x, y, z)| {
        (0..extent(snapshot, axis)).map(move |at| match axis {
            Grid3dAxis::X => (at, y, z),
            Grid3dAxis::Y => (x, at, z),
            Grid3dAxis::Z => (x, y, at),
        })
    }).filter(|cell| layers.shows(*cell)))
}

/// 🧭️ The neighbour one step along `direction` (`+X, -X, +Y, -Y, +Z, -Z`), wrapping on periodic axes.
pub fn neighbour(snapshot: &Grid3dSnapshot, (x, y, z): Cell, direction: usize) -> Option<Cell> {
    let step = |at: u32, size: u32, forward: bool, periodic: bool| -> Option<u32> {
        match (forward, at) {
            (true, at) if at + 1 < size => Some(at + 1),
            (true, _) => periodic.then_some(0),
            (false, 0) => periodic.then(|| size.saturating_sub(1)),
            (false, at) => Some(at - 1),
        }
    };
    let forward = direction % 2 == 0;
    Some(match direction / 2 {
        0 => (step(x, snapshot.width, forward, snapshot.periodic_x)?, y, z),
        1 => (x, step(y, snapshot.height, forward, snapshot.periodic_y)?, z),
        _ => (x, y, step(z, snapshot.depth, forward, snapshot.periodic_z)?),
    })
}

/// 🕸️ The anchors together with their visible face neighbours.
pub fn neighbour_cells(snapshot: &Grid3dSnapshot, anchors: &[Cell], layers: Layers) -> Vec<Cell> {
    ordered(anchors.iter().copied().chain(anchors.iter().flat_map(|&cell| (0..6).filter_map(move |direction| neighbour(snapshot, cell, direction))).filter(|cell| layers.shows(*cell))))
}

fn masked(snapshot: &Grid3dSnapshot, (x, y, z): Cell) -> bool {
    masked_index(snapshot, x, y, z).is_some()
}

fn release(snapshot: &Grid3dSnapshot, (x, y, z): Cell, batch: &mut Vec<Grid3dMutation>) {
    if pinned_index(snapshot, x, y, z).is_some() {
        batch.push(unpin_cell(x, y, z));
    }
    if restricted_index(snapshot, x, y, z).is_some() {
        batch.push(unrestrict_cell(x, y, z));
    }
}

/// 🚷️ Whether the cell's restriction rules the tile out.
pub fn excludes(snapshot: &Grid3dSnapshot, (x, y, z): Cell, tile_id: &str) -> bool {
    restricted_index(snapshot, x, y, z).is_some_and(|index| !snapshot.restricted[index].tile_ids.iter().any(|allowed| allowed == tile_id))
}

/// 📌️ Fixes every unmasked cell to one tile, leaving restrictions alone; when any of them rules the tile out, nothing is pinned and the number of such cells is the refusal.
pub fn pin_batch(snapshot: &Grid3dSnapshot, cells: &[Cell], tile_id: &str) -> Result<Vec<Grid3dMutation>, usize> {
    let open = || cells.iter().copied().filter(|&cell| !masked(snapshot, cell));
    let excluded = open().filter(|&cell| excludes(snapshot, cell, tile_id)).count();
    if excluded > 0 {
        return Err(excluded);
    }
    Ok(open()
        .filter(|&(x, y, z)| pinned_index(snapshot, x, y, z).is_none_or(|index| snapshot.pinned[index].tile_id != tile_id))
        .map(|(x, y, z)| pin_cell(Grid3dPinnedCell { x, y, z, tile_id: tile_id.to_string() }))
        .collect())
}

/// 🎚️ Keeps only the named tiles as candidates of every unmasked cell, leaving pins alone; when any of them is pinned to a tile
/// outside these, nothing is restricted and the number of such cells is the refusal.
pub fn restrict_batch(snapshot: &Grid3dSnapshot, cells: &[Cell], tile_ids: &[String]) -> Result<Vec<Grid3dMutation>, usize> {
    let mut wanted = tile_ids.to_vec();
    wanted.sort();
    wanted.dedup();
    let open = || cells.iter().copied().filter(|&cell| !masked(snapshot, cell));
    let excluded = open().filter(|&(x, y, z)| pinned_index(snapshot, x, y, z).is_some_and(|index| !wanted.contains(&snapshot.pinned[index].tile_id))).count();
    if excluded > 0 {
        return Err(excluded);
    }
    Ok(open()
        .filter(|&(x, y, z)| restricted_index(snapshot, x, y, z).is_none_or(|index| snapshot.restricted[index].tile_ids != wanted))
        .map(|(x, y, z)| restrict_cell(Grid3dRestrictedCell { x, y, z, tile_ids: wanted.clone() }))
        .collect())
}

/// 🕊️ Drops every pin and restriction of the cells.
pub fn release_batch(snapshot: &Grid3dSnapshot, cells: &[Cell]) -> Vec<Grid3dMutation> {
    let mut batch = Vec::new();
    cells.iter().for_each(|&cell| release(snapshot, cell, &mut batch));
    batch
}

/// 🚫️ Carves the cells out; when any of them is pinned or restricted, nothing is masked and the number of such cells is the refusal.
pub fn mask_batch(snapshot: &Grid3dSnapshot, cells: &[Cell]) -> Result<Vec<Grid3dMutation>, usize> {
    let open = || cells.iter().copied().filter(|&cell| !masked(snapshot, cell));
    let held = open().filter(|&(x, y, z)| pinned_index(snapshot, x, y, z).is_some() || restricted_index(snapshot, x, y, z).is_some()).count();
    if held > 0 {
        return Err(held);
    }
    Ok(open().map(|(x, y, z)| mask_cell(Grid3dCell { x, y, z })).collect())
}

/// 🔓️ Puts carved cells back.
pub fn unmask_batch(snapshot: &Grid3dSnapshot, cells: &[Cell]) -> Vec<Grid3dMutation> {
    cells.iter().filter(|&&cell| masked(snapshot, cell)).map(|&(x, y, z)| unmask_cell(x, y, z)).collect()
}

/// 📥️ Turns the shown assignment into pins, for the given cells or, when there are none, for every visible cell: one pin
/// per cell by position, or packed rows when there are more than a batch of them.
pub fn keep_batch(snapshot: &Grid3dSnapshot, assignments: &[Grid3dAssignment], cells: &[Cell], layers: Layers) -> Vec<Grid3dMutation> {
    let wanted: BTreeSet<Cell> = cells.iter().copied().collect();
    let tiles: std::collections::BTreeMap<&str, u16> = snapshot.tiles.iter().zip(0..set_cell_pins::UNPIN).map(|(tile, index)| (tile.id.as_str(), index)).collect();
    let pinned: std::collections::BTreeMap<Cell, &str> = snapshot.pinned.iter().map(|cell| ((cell.x, cell.y, cell.z), cell.tile_id.as_str())).collect();
    let carved: BTreeSet<Cell> = snapshot.masked.iter().map(|cell| (cell.x, cell.y, cell.z)).collect();
    let mut changed: Vec<(Cell, u16, &str)> = Vec::new();
    for row in assignments {
        let cell = (row.x, row.y, row.z);
        let chosen = if wanted.is_empty() { layers.shows(cell) } else { wanted.contains(&cell) };
        if !chosen || row.x >= snapshot.width || row.y >= snapshot.height || row.z >= snapshot.depth || carved.contains(&cell) {
            continue;
        }
        let Some(&tile) = tiles.get(row.tile_id.as_str()) else { continue };
        if pinned.get(&cell) != Some(&row.tile_id.as_str()) {
            changed.push((cell, tile, row.tile_id.as_str()));
        }
    }
    if changed.len() <= BATCH_CELL_LIMIT {
        return changed.into_iter().map(|((x, y, z), _, tile_id)| pin_cell(Grid3dPinnedCell { x, y, z, tile_id: tile_id.to_string() })).collect();
    }
    let mut words = vec![set_cell_pins::KEEP_PIN; snapshot.width as usize * snapshot.height as usize * snapshot.depth as usize];
    changed.into_iter().for_each(|((x, y, z), tile, _)| words[cell_index(snapshot, x, y, z)] = tile);
    let layout = set_cell_pins::cell_layout(snapshot);
    words.chunks(set_cell_pins::CELLS_PER_ROW).zip(0..).filter(|(row, _)| row.iter().any(|word| *word != set_cell_pins::KEEP_PIN)).map(|(row, at)| set_cell_pins::set_cell_pins(layout.clone(), at * set_cell_pins::CELLS_PER_ROW as u32, set_cell_pins::pack_words(row))).collect()
}

/// 🚦️ Whether tile `a` allows tile `b` one step along `direction`: the last rule that names the pair decides, an unnamed pair is forbidden.
pub fn compatible(snapshot: &Grid3dSnapshot, a: &str, direction: usize, b: &str) -> bool {
    snapshot.rules.iter().rev().find_map(|rule| {
        let at = rule.direction.stencil_index();
        ((at == direction && rule.tile_a_id == a && rule.tile_b_id == b) || (at == direction ^ 1 && rule.tile_a_id == b && rule.tile_b_id == a)).then_some(rule.allowed)
    }) == Some(true)
}

/// 🎲️ The tile indices a cell's own state admits, before its neighbours are asked.
pub fn domain(snapshot: &Grid3dSnapshot, states: &[CellState], (x, y, z): Cell) -> Vec<usize> {
    match states.get(cell_index(snapshot, x, y, z)) {
        None | Some(CellState::Masked | CellState::Contradiction) => Vec::new(),
        Some(CellState::Pinned(tile) | CellState::Decided(tile)) => vec![*tile],
        Some(CellState::Restricted(_)) => restricted_index(snapshot, x, y, z).map_or_else(Vec::new, |index| (0..snapshot.tiles.len()).filter(|&tile| snapshot.restricted[index].tile_ids.contains(&snapshot.tiles[tile].id)).collect()),
        Some(CellState::Open(_)) => (0..snapshot.tiles.len()).collect(),
    }
}

/// 🕸️ The tiles of `of` that some tile of `others`, one step along `direction`, still allows.
pub fn supported(snapshot: &Grid3dSnapshot, of: &[usize], direction: usize, others: &[usize]) -> Vec<usize> {
    of.iter().copied().filter(|&tile| others.iter().any(|&other| compatible(snapshot, &snapshot.tiles[tile].id, direction, &snapshot.tiles[other].id))).collect()
}

/// 🧮️ The candidates of one cell after its six neighbours had their say once; a masked neighbour has none.
pub fn candidates(snapshot: &Grid3dSnapshot, states: &[CellState], cell: Cell) -> Vec<usize> {
    (0..6).fold(domain(snapshot, states, cell), |left, direction| match neighbour(snapshot, cell, direction).filter(|&next| !masked(snapshot, next)) {
        Some(next) => supported(snapshot, &left, direction, &domain(snapshot, states, next)),
        None => left,
    })
}

/// 🎯️ The keyboard cursor: the visible cell selected last.
pub fn cursor(snapshot: &Grid3dSnapshot, selected: &[String], layers: Layers) -> Option<Cell> {
    selected.iter().rev().find_map(|id| cells_of(snapshot, std::slice::from_ref(id), layers).first().copied())
}

/// 📦️ Every visible cell.
pub fn every(snapshot: &Grid3dSnapshot, layers: Layers) -> Vec<Cell> {
    ordered((0..snapshot.depth).flat_map(|z| (0..snapshot.height).flat_map(move |y| (0..snapshot.width).map(move |x| (x, y, z)))).filter(|cell| layers.shows(*cell)))
}

/// ⌨️ Moves the cursor one visible cell, or stays at a border; `extend` keeps the selection. The cell reached is listed last, so it
/// is the next cursor. Without a cursor the first visible cell is taken.
pub fn step(snapshot: &Grid3dSnapshot, selected: &[String], direction: usize, extend: bool, layers: Layers) -> Vec<Cell> {
    let next = match cursor(snapshot, selected, layers) {
        Some(at) => Some(neighbour(snapshot, at, direction).filter(|cell| layers.shows(*cell)).unwrap_or(at)),
        None => every(snapshot, layers).first().copied(),
    };
    let mut kept: Vec<Cell> = if extend { selected.iter().filter_map(|id| cells_of(snapshot, std::slice::from_ref(id), layers).first().copied()).collect() } else { Vec::new() };
    kept.retain(|cell| Some(*cell) != next);
    kept.extend(next);
    kept
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
