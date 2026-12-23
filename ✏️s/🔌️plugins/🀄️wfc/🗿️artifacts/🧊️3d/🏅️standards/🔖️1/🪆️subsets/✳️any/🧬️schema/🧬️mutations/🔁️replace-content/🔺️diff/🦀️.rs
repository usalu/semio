//! 🔺️ Diff builder for `ReplaceContent` — every held row removed, every carried row inserted. Content that breaks an
//! invariant of the document is refused whole.

use crate::diff::{Wfc3dDiff, Wfc3dEdgesDelta, Wfc3dEdgesInsertion, Wfc3dEdgesRemoval, Wfc3dRulesDelta, Wfc3dRulesInsertion, Wfc3dRulesRemoval, Wfc3dSlotsDelta, Wfc3dSlotsInsertion, Wfc3dSlotsRemoval, Wfc3dTilesDelta, Wfc3dTilesInsertion, Wfc3dTilesRemoval};
use crate::schema::snapshot::Wfc3dSnapshot;
use std::collections::HashSet;

/// 🔤️ Whether the ids of a list ascend strictly, which also makes them unique.
fn ascending<'rows>(mut ids: impl Iterator<Item = &'rows str>) -> bool {
    let Some(mut held) = ids.next() else { return true };
    ids.all(|id| std::mem::replace(&mut held, id) < id)
}

/// 🚧️ The first invariant `content` breaks.
fn broken(content: &super::Wfc3dContent) -> Option<&'static str> {
    if let Err(reason) = content.solver.validate() {
        return Some(reason);
    }
    if !(ascending(content.slots.iter().map(|row| row.id.as_str())) && ascending(content.edges.iter().map(|row| row.id.as_str())) && ascending(content.tiles.iter().map(|row| row.id.as_str())) && ascending(content.rules.iter().map(|row| row.id.as_str()))) {
        return Some("Every list must hold unique ids in ascending order.");
    }
    let tiles: HashSet<&str> = content.tiles.iter().map(|tile| tile.id.as_str()).collect();
    let slots: HashSet<&str> = content.slots.iter().map(|slot| slot.id.as_str()).collect();
    if content.tiles.iter().any(|tile| tile.weight.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)) {
        return Some("Every tile must carry a positive selection weight.");
    }
    if content.slots.iter().any(|slot| slot.width <= 0.0 || slot.height <= 0.0 || slot.depth <= 0.0) {
        return Some("Every slot must have a positive width, height and depth.");
    }
    if content.slots.iter().any(|slot| !slot.restricted_tile_ids.windows(2).all(|pair| pair[0] < pair[1])) {
        return Some("Every slot must list its restricted tiles sorted and unique.");
    }
    if content.slots.iter().any(|slot| slot.pinned_tile_id.iter().chain(&slot.restricted_tile_ids).any(|id| !tiles.contains(id.as_str()))) {
        return Some("A slot names a tile the content does not have.");
    }
    if content.slots.iter().any(|slot| !slot.restricted_tile_ids.is_empty() && slot.pinned_tile_id.as_ref().is_some_and(|pinned| !slot.restricted_tile_ids.contains(pinned))) {
        return Some("A slot is pinned to a tile its restriction excludes. Change or lift the restriction first.");
    }
    if content.edges.iter().any(|edge| edge.from_slot_id == edge.to_slot_id || !slots.contains(edge.from_slot_id.as_str()) || !slots.contains(edge.to_slot_id.as_str())) {
        return Some("An edge must join two different slots of the content.");
    }
    if content.rules.iter().any(|rule| !tiles.contains(rule.tile_a_id.as_str()) || !tiles.contains(rule.tile_b_id.as_str())) {
        return Some("A rule names a tile the content does not have.");
    }
    None
}

pub fn diff(payload: &super::ReplaceContent, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    let content = &payload.content;
    if let Some(reason) = broken(content) {
        return protocol::MutationOutcome::error("mutation.invariant", reason.to_string(), Vec::<String>::new());
    }
    if content.is_held_by(base) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The document already holds this content.".to_string());
    }
    protocol::MutationOutcome::new(Wfc3dDiff {
        seed: (content.seed != base.seed).then_some(content.seed),
        solver: (content.solver != base.solver).then_some(content.solver),
        slots: Wfc3dSlotsDelta {
            removed: base.slots.iter().enumerate().map(|(index, row)| Wfc3dSlotsRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.slots.iter().cloned().enumerate().map(|(index, row)| Wfc3dSlotsInsertion { index, row }).collect(),
            ..Default::default()
        },
        edges: Wfc3dEdgesDelta {
            removed: base.edges.iter().enumerate().map(|(index, row)| Wfc3dEdgesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.edges.iter().cloned().enumerate().map(|(index, row)| Wfc3dEdgesInsertion { index, row }).collect(),
            ..Default::default()
        },
        tiles: Wfc3dTilesDelta {
            removed: base.tiles.iter().enumerate().map(|(index, row)| Wfc3dTilesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.tiles.iter().cloned().enumerate().map(|(index, row)| Wfc3dTilesInsertion { index, row }).collect(),
            ..Default::default()
        },
        rules: Wfc3dRulesDelta {
            removed: base.rules.iter().enumerate().map(|(index, row)| Wfc3dRulesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.rules.iter().cloned().enumerate().map(|(index, row)| Wfc3dRulesInsertion { index, row }).collect(),
            ..Default::default()
        },
        ..Default::default()
    })
}
