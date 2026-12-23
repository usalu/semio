//! 🔺️ Diff builder for `ReplaceContent` — every held row removed, every carried row inserted. Content that breaks an
//! invariant of the document is refused whole.

use crate::diff::{Wfc2dDiff, Wfc2dEdgesDelta, Wfc2dEdgesInsertion, Wfc2dEdgesRemoval, Wfc2dRulesDelta, Wfc2dRulesInsertion, Wfc2dRulesRemoval, Wfc2dSlotsDelta, Wfc2dSlotsInsertion, Wfc2dSlotsRemoval, Wfc2dTilesDelta, Wfc2dTilesInsertion, Wfc2dTilesRemoval};
use crate::schema::snapshot::Wfc2dSnapshot;
use std::collections::HashSet;

/// 🔤️ Whether the ids of a list ascend strictly, which also makes them unique.
fn ascending<'rows>(mut ids: impl Iterator<Item = &'rows str>) -> bool {
    let Some(mut held) = ids.next() else { return true };
    ids.all(|id| std::mem::replace(&mut held, id) < id)
}

/// 🚧️ The first invariant `content` breaks.
fn broken(content: &super::Wfc2dContent) -> Option<&'static str> {
    if let Err(reason) = content.solver.validate() {
        return Some(reason);
    }
    if !(ascending(content.slots.iter().map(|row| row.id.as_str())) && ascending(content.edges.iter().map(|row| row.id.as_str())) && ascending(content.tiles.iter().map(|row| row.id.as_str())) && ascending(content.rules.iter().map(|row| row.id.as_str()))) {
        return Some("Every list must hold unique ids in ascending order.");
    }
    let tiles: HashSet<&str> = content.tiles.iter().map(|tile| tile.id.as_str()).collect();
    let slots: HashSet<&str> = content.slots.iter().map(|slot| slot.id.as_str()).collect();
    if content.tiles.len() > usize::from(u16::MAX - 1) || content.tiles.iter().any(|tile| !(tile.weight >= 0.0)) {
        return Some("A document holds at most 65,534 tiles, none with a negative weight.");
    }
    if content.slots.iter().any(|slot| !(slot.width > 0.0 && slot.height > 0.0)) {
        return Some("Every slot must have a positive width and height.");
    }
    if content.slots.iter().any(|slot| !slot.allowed_tile_ids.windows(2).all(|pair| pair[0] < pair[1])) {
        return Some("Every slot must list its allowed tiles sorted and unique.");
    }
    if content.slots.iter().any(|slot| slot.pinned_tile_id.iter().chain(&slot.allowed_tile_ids).any(|id| !tiles.contains(id.as_str()))) {
        return Some("A slot names a tile the content does not have.");
    }
    if content.slots.iter().any(|slot| slot.pinned_tile_id.as_deref().is_some_and(|tile| slot.excludes(tile))) {
        return Some("A slot must not pin a tile its restriction excludes.");
    }
    if content.edges.iter().any(|edge| edge.relation.is_empty() || !slots.contains(edge.from_slot_id.as_str()) || !slots.contains(edge.to_slot_id.as_str())) {
        return Some("An edge must name a relation and join slots of the content.");
    }
    if content.rules.iter().any(|rule| !tiles.contains(rule.tile_a_id.as_str()) || !tiles.contains(rule.tile_b_id.as_str())) {
        return Some("A rule names a tile the content does not have.");
    }
    None
}

pub fn diff(payload: &super::ReplaceContent, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
    let content = &payload.content;
    if let Some(reason) = broken(content) {
        return protocol::MutationOutcome::error("mutation.invariant", reason.to_string(), Vec::<String>::new());
    }
    if content.is_held_by(base) {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The document already holds this content.".to_string());
    }
    protocol::MutationOutcome::new(Wfc2dDiff {
        seed: (content.seed != base.seed).then_some(content.seed),
        solver: (content.solver != base.solver).then_some(content.solver),
        slots: Wfc2dSlotsDelta {
            removed: base.slots.iter().enumerate().map(|(index, row)| Wfc2dSlotsRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.slots.iter().cloned().enumerate().map(|(index, row)| Wfc2dSlotsInsertion { index, row }).collect(),
            ..Default::default()
        },
        edges: Wfc2dEdgesDelta {
            removed: base.edges.iter().enumerate().map(|(index, row)| Wfc2dEdgesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.edges.iter().cloned().enumerate().map(|(index, row)| Wfc2dEdgesInsertion { index, row }).collect(),
            ..Default::default()
        },
        tiles: Wfc2dTilesDelta {
            removed: base.tiles.iter().enumerate().map(|(index, row)| Wfc2dTilesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.tiles.iter().cloned().enumerate().map(|(index, row)| Wfc2dTilesInsertion { index, row }).collect(),
            ..Default::default()
        },
        rules: Wfc2dRulesDelta {
            removed: base.rules.iter().enumerate().map(|(index, row)| Wfc2dRulesRemoval { id: row.id.clone(), index }).collect(),
            inserted: content.rules.iter().cloned().enumerate().map(|(index, row)| Wfc2dRulesInsertion { index, row }).collect(),
            ..Default::default()
        },
        ..Default::default()
    })
}
