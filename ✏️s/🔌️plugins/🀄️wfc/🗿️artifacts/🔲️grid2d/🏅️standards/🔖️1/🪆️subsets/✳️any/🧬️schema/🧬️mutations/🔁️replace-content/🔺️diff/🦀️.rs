//! 🔺️ Diff builder for `ReplaceContent` — every held row removed, every carried row inserted. Content that breaks an
//! invariant of the document is refused whole.

use crate::diff::{Grid2dDiff, Grid2dTilesDelta, Grid2dTilesInsertion, Grid2dTilesRemoval, Grid2dRulesDelta, Grid2dRulesInsertion, Grid2dRulesRemoval, Grid2dPinnedDelta, Grid2dPinnedInsertion, Grid2dPinnedRemoval, Grid2dMaskedDelta, Grid2dMaskedInsertion, Grid2dMaskedRemoval, Grid2dRestrictedDelta, Grid2dRestrictedInsertion, Grid2dRestrictedRemoval};
use crate::schema::snapshot::{Grid2dSnapshot, WFC_GRID2D_MAX_EXTENT};
use std::collections::HashSet;

/// 🔂️ Whether no key of a list repeats.
fn unique<K: std::hash::Hash + Eq>(keys: impl Iterator<Item = K>) -> bool {
    let mut seen = HashSet::new();
    keys.into_iter().all(|key| seen.insert(key))
}

/// 🚧️ The first invariant `content` breaks.
fn broken(content: &super::Grid2dContent) -> Option<&'static str> {
    if let Some(refusal) = content.solver.refusal() {
        return Some(refusal);
    }
    let extent = 1..=WFC_GRID2D_MAX_EXTENT;
    if !(extent.contains(&content.width) && extent.contains(&content.height)) {
        return Some("The grid extent is out of range.");
    }
    if ![content.cell_width, content.cell_height].iter().all(|size| size.is_finite() && *size > 0.0) {
        return Some("Every cell size must be finite and positive.");
    }
    if !(unique(content.tiles.iter().map(|tile| tile.id.as_str())) && unique(content.rules.iter().map(|rule| rule.id.as_str())) && unique(content.pinned.iter().map(|cell| (cell.x, cell.y))) && unique(content.masked.iter().map(|cell| (cell.x, cell.y))) && unique(content.restricted.iter().map(|cell| (cell.x, cell.y)))) {
        return Some("Ids and cells may not repeat within a list.");
    }
    let tiles: HashSet<&str> = content.tiles.iter().map(|tile| tile.id.as_str()).collect();
    if content.tiles.iter().any(|tile| tile.id.is_empty() || !(tile.weight.is_finite() && tile.weight > 0.0)) {
        return Some("Every tile must carry an id and a finite positive weight.");
    }
    if content.rules.iter().any(|rule| rule.id.is_empty() || !tiles.contains(rule.tile_a_id.as_str()) || !tiles.contains(rule.tile_b_id.as_str())) {
        return Some("A rule names a tile the content does not have.");
    }
    if !unique(content.rules.iter().map(|rule| (rule.tile_a_id.as_str(), rule.tile_b_id.as_str(), rule.direction))) {
        return Some("Two rules constrain the same pair and direction.");
    }
    let inside = |x: u32, y: u32| x < content.width && y < content.height;
    let masked: HashSet<(u32, u32)> = content.masked.iter().map(|cell| (cell.x, cell.y)).collect();
    if content.masked.iter().any(|cell| !inside(cell.x, cell.y)) {
        return Some("A masked cell lies outside the grid.");
    }
    if content.pinned.iter().any(|cell| !inside(cell.x, cell.y) || masked.contains(&(cell.x, cell.y)) || !tiles.contains(cell.tile_id.as_str())) {
        return Some("A pinned cell must be an unmasked cell of the grid holding a known tile.");
    }
    if content.restricted.iter().any(|cell| !inside(cell.x, cell.y) || cell.tile_ids.is_empty() || !cell.tile_ids.windows(2).all(|pair| pair[0] < pair[1]) || cell.tile_ids.iter().any(|id| !tiles.contains(id.as_str()))) {
        return Some("A restricted cell must be a cell of the grid listing known tiles sorted and unique.");
    }
    if content.pinned.iter().any(|pin| content.restricted.iter().any(|cell| cell.x == pin.x && cell.y == pin.y && !cell.tile_ids.contains(&pin.tile_id))) {
        return Some("A pinned cell may not exclude its own tile.");
    }
    None
}

pub fn diff(payload: &super::ReplaceContent, base: &Grid2dSnapshot) -> protocol::MutationOutcome<Grid2dDiff> {
    let content = &payload.content;
    if let Some(reason) = broken(content) {
        return protocol::MutationOutcome::error("mutation.invariant", reason.to_string(), Vec::<String>::new());
    }
    if content.is_held_by(base) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The document already holds this content.".to_string());
    }
    protocol::MutationOutcome::new(Grid2dDiff {
        seed: (content.seed != base.seed).then_some(content.seed),
        solver: (content.solver != base.solver).then_some(content.solver),
        width: (content.width != base.width).then_some(content.width),
        height: (content.height != base.height).then_some(content.height),
        cell_width: (content.cell_width != base.cell_width).then_some(content.cell_width),
        cell_height: (content.cell_height != base.cell_height).then_some(content.cell_height),
        periodic_x: (content.periodic_x != base.periodic_x).then_some(content.periodic_x),
        periodic_y: (content.periodic_y != base.periodic_y).then_some(content.periodic_y),
        tiles: Grid2dTilesDelta {
            removed: base.tiles.iter().enumerate().map(|(index, row)| Grid2dTilesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.tiles.iter().cloned().enumerate().map(|(index, row)| Grid2dTilesInsertion { index, row }).collect(),
            ..Default::default()
        },
        rules: Grid2dRulesDelta {
            removed: base.rules.iter().enumerate().map(|(index, row)| Grid2dRulesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.rules.iter().cloned().enumerate().map(|(index, row)| Grid2dRulesInsertion { index, row }).collect(),
            ..Default::default()
        },
        pinned: Grid2dPinnedDelta {
            removed: base.pinned.iter().enumerate().map(|(index, row)| Grid2dPinnedRemoval { id: format!("{},{}", row.x, row.y), index }).collect(),
            inserted: content.pinned.iter().cloned().enumerate().map(|(index, row)| Grid2dPinnedInsertion { index, row }).collect(),
            ..Default::default()
        },
        masked: Grid2dMaskedDelta {
            removed: base.masked.iter().enumerate().map(|(index, row)| Grid2dMaskedRemoval { id: format!("{},{}", row.x, row.y), index }).collect(),
            inserted: content.masked.iter().cloned().enumerate().map(|(index, row)| Grid2dMaskedInsertion { index, row }).collect(),
            ..Default::default()
        },
        restricted: Grid2dRestrictedDelta {
            removed: base.restricted.iter().enumerate().map(|(index, row)| Grid2dRestrictedRemoval { id: format!("{},{}", row.x, row.y), index }).collect(),
            inserted: content.restricted.iter().cloned().enumerate().map(|(index, row)| Grid2dRestrictedInsertion { index, row }).collect(),
            ..Default::default()
        },
        ..Default::default()
    })
}
