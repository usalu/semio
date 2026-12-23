//! 🔺️ Diff builder for `ReplaceContent` — every held row removed, every carried row inserted. Content that breaks an
//! invariant of the document is refused whole.

use crate::diff::{Grid3dAxisPatch, Grid3dAxisSize, Grid3dDiff, Grid3dMaskedDelta, Grid3dMaskedInsertion, Grid3dMaskedRemoval, Grid3dPinnedDelta, Grid3dPinnedInsertion, Grid3dPinnedRemoval, Grid3dRestrictedDelta, Grid3dRestrictedInsertion, Grid3dRestrictedRemoval, Grid3dRulesDelta, Grid3dRulesInsertion, Grid3dRulesRemoval, Grid3dTilesDelta, Grid3dTilesInsertion, Grid3dTilesRemoval};
use crate::schema::snapshot::*;
use std::collections::{HashMap, HashSet};

/// 🔤️ Whether no key appears twice.
fn unique<K: std::hash::Hash + Eq>(mut keys: impl Iterator<Item = K>) -> bool {
    let mut seen = HashSet::new();
    keys.all(|key| seen.insert(key))
}

/// 📏️ The patch from the held sizes of one axis to the carried ones; none when they agree.
fn axis(held: &[f64], next: &[f64]) -> Option<Grid3dAxisPatch> {
    let sizes = next.iter().enumerate().filter(|(index, size)| held.get(*index) != Some(*size)).map(|(index, size)| Grid3dAxisSize { index: index as u32, size: *size }).collect();
    let patch = Grid3dAxisPatch { length: (held.len() != next.len()).then_some(next.len() as u32), sizes };
    (!patch.is_empty()).then_some(patch)
}

/// 🚧️ The first invariant `content` breaks.
fn broken(content: &super::Grid3dContent) -> Option<&'static str> {
    let cells = cell_count(content.width, content.height, content.depth);
    if cells == 0 || cells > MAX_GRID3D_CELLS as u64 {
        return Some("The grid must hold at least one cell and at most the allowed number of cells. / Das Raster braucht mindestens eine Zelle und höchstens die erlaubte Anzahl.");
    }
    if [(content.width, &content.cell_sizes_x), (content.height, &content.cell_sizes_y), (content.depth, &content.cell_sizes_z)].into_iter().any(|(extent, sizes)| sizes.len() != extent as usize || sizes.iter().any(|size| !size.is_finite() || *size <= 0.0)) {
        return Some("Every axis needs one finite positive size per cell. / Jede Achse braucht eine endliche positive Größe je Zelle.");
    }
    if content.solver.refusal().is_some() {
        return Some("The solver settings are refused. / Die Löser-Einstellungen werden abgelehnt.");
    }
    if content.tiles.len() > MAX_GRID3D_TILES || content.rules.len() > MAX_GRID3D_RULES {
        return Some("The content holds more tiles or rules than a document may. / Der Inhalt hat mehr Kacheln oder Regeln, als ein Dokument fassen darf.");
    }
    if content.tiles.iter().any(|tile| tile.id.is_empty() || !tile.weight.is_finite() || tile.weight <= 0.0) || content.rules.iter().any(|rule| rule.id.is_empty()) {
        return Some("Every tile and rule needs an id, and every tile a finite positive weight. / Jede Kachel und Regel braucht eine Id und jede Kachel ein endliches positives Gewicht.");
    }
    let inside = |x: u32, y: u32, z: u32| x < content.width && y < content.height && z < content.depth;
    if !(unique(content.tiles.iter().map(|tile| tile.id.as_str()))
        && unique(content.rules.iter().map(|rule| rule.id.as_str()))
        && unique(content.pinned.iter().map(|cell| (cell.x, cell.y, cell.z)))
        && unique(content.masked.iter().map(|cell| (cell.x, cell.y, cell.z)))
        && unique(content.restricted.iter().map(|cell| (cell.x, cell.y, cell.z))))
    {
        return Some("Every list must name each tile, rule and cell once. / Jede Liste muss jede Kachel, Regel und Zelle einmal nennen.");
    }
    if !(content.pinned.iter().all(|cell| inside(cell.x, cell.y, cell.z)) && content.masked.iter().all(|cell| inside(cell.x, cell.y, cell.z)) && content.restricted.iter().all(|cell| inside(cell.x, cell.y, cell.z))) {
        return Some("A cell lies outside the grid. / Eine Zelle liegt außerhalb des Rasters.");
    }
    let tiles: HashSet<&str> = content.tiles.iter().map(|tile| tile.id.as_str()).collect();
    let masked: HashSet<(u32, u32, u32)> = content.masked.iter().map(|cell| (cell.x, cell.y, cell.z)).collect();
    if content.rules.iter().any(|rule| !tiles.contains(rule.tile_a_id.as_str()) || !tiles.contains(rule.tile_b_id.as_str())) || content.pinned.iter().any(|cell| !tiles.contains(cell.tile_id.as_str())) {
        return Some("A rule or pin names a tile the content does not have. / Eine Regel oder Anheftung nennt eine Kachel, die der Inhalt nicht hat.");
    }
    if content.restricted.iter().any(|cell| cell.tile_ids.is_empty() || !unique(cell.tile_ids.iter()) || cell.tile_ids.iter().any(|id| !tiles.contains(id.as_str()))) {
        return Some("A restricted cell needs at least one known tile, each once. / Eine eingeschränkte Zelle braucht mindestens eine bekannte Kachel, jede einmal.");
    }
    if content.pinned.iter().any(|cell| masked.contains(&(cell.x, cell.y, cell.z))) || content.restricted.iter().any(|cell| masked.contains(&(cell.x, cell.y, cell.z))) {
        return Some("A masked cell cannot be pinned or restricted. / Eine ausgeblendete Zelle kann weder angeheftet noch eingeschränkt werden.");
    }
    let restricted: HashMap<(u32, u32, u32), &[String]> = content.restricted.iter().map(|cell| ((cell.x, cell.y, cell.z), cell.tile_ids.as_slice())).collect();
    if content.pinned.iter().any(|cell| restricted.get(&(cell.x, cell.y, cell.z)).is_some_and(|allowed| !allowed.contains(&cell.tile_id))) {
        return Some("A cell is pinned to a tile its restriction excludes; change or lift the restriction first. / Eine Zelle ist an eine Kachel angeheftet, die ihre Einschränkung ausschließt; zuerst die Einschränkung ändern oder aufheben.");
    }
    None
}

pub fn diff(payload: &super::ReplaceContent, base: &Grid3dSnapshot) -> protocol::MutationOutcome<Grid3dDiff> {
    let content = &payload.content;
    if let Some(reason) = broken(content) {
        return protocol::MutationOutcome::error("mutation.invariant", reason.to_string(), Vec::<String>::new());
    }
    if content.is_held_by(base) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The document already holds this content. / Das Dokument hat diesen Inhalt bereits.".to_string());
    }
    protocol::MutationOutcome::new(Grid3dDiff {
        seed: (content.seed != base.seed).then_some(content.seed),
        width: (content.width != base.width).then_some(content.width),
        height: (content.height != base.height).then_some(content.height),
        depth: (content.depth != base.depth).then_some(content.depth),
        cell_sizes_x: axis(&base.cell_sizes_x, &content.cell_sizes_x),
        cell_sizes_y: axis(&base.cell_sizes_y, &content.cell_sizes_y),
        cell_sizes_z: axis(&base.cell_sizes_z, &content.cell_sizes_z),
        periodic_x: (content.periodic_x != base.periodic_x).then_some(content.periodic_x),
        periodic_y: (content.periodic_y != base.periodic_y).then_some(content.periodic_y),
        periodic_z: (content.periodic_z != base.periodic_z).then_some(content.periodic_z),
        solver: (content.solver != base.solver).then(|| content.solver.clone()),
        tiles: Grid3dTilesDelta {
            removed: base.tiles.iter().enumerate().map(|(index, row)| Grid3dTilesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.tiles.iter().cloned().enumerate().map(|(index, row)| Grid3dTilesInsertion { index, row }).collect(),
            ..Default::default()
        },
        rules: Grid3dRulesDelta {
            removed: base.rules.iter().enumerate().map(|(index, row)| Grid3dRulesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.rules.iter().cloned().enumerate().map(|(index, row)| Grid3dRulesInsertion { index, row }).collect(),
            ..Default::default()
        },
        pinned: Grid3dPinnedDelta {
            removed: base.pinned.iter().enumerate().map(|(index, row)| Grid3dPinnedRemoval { id: cell_key(row.x, row.y, row.z), index }).collect(),
            inserted: content.pinned.iter().cloned().enumerate().map(|(index, row)| Grid3dPinnedInsertion { index, row }).collect(),
            ..Default::default()
        },
        masked: Grid3dMaskedDelta {
            removed: base.masked.iter().enumerate().map(|(index, row)| Grid3dMaskedRemoval { id: cell_key(row.x, row.y, row.z), index }).collect(),
            inserted: content.masked.iter().cloned().enumerate().map(|(index, row)| Grid3dMaskedInsertion { index, row }).collect(),
            ..Default::default()
        },
        restricted: Grid3dRestrictedDelta {
            removed: base.restricted.iter().enumerate().map(|(index, row)| Grid3dRestrictedRemoval { id: cell_key(row.x, row.y, row.z), index }).collect(),
            inserted: content.restricted.iter().cloned().enumerate().map(|(index, row)| Grid3dRestrictedInsertion { index, row }).collect(),
            ..Default::default()
        },
        ..Default::default()
    })
}
