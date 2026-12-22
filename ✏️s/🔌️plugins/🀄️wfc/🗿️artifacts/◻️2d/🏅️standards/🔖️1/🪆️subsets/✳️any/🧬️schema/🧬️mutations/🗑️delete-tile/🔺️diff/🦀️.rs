//! 🔺️ Sparse diff builder for `DeleteTile` — a real id-keyed delta, never a whole-snapshot capture.

use crate::diff::{Wfc2dDiff, Wfc2dOptionalText, Wfc2dSlotPatch, Wfc2dRulesDelta, Wfc2dSlotsDelta, Wfc2dSlotsModification, Wfc2dTilesDelta};
use crate::schema::snapshot::{Wfc2dSlot, Wfc2dSnapshot};

pub fn diff(payload: &super::DeleteTile, base: &Wfc2dSnapshot) -> protocol::MutationOutcome<Wfc2dDiff> {
    if !base.tiles.iter().any(|tile| tile.id == payload.id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Tile \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    }
    let orphaned_rules: Vec<String> = base.rules.iter().filter(|rule| rule.tile_a_id == payload.id || rule.tile_b_id == payload.id).map(|rule| rule.id.clone()).collect();
    let pinned = |slot: &Wfc2dSlot| slot.pinned_tile_id.as_deref() == Some(payload.id.as_str());
    let allowed = |slot: &Wfc2dSlot| slot.allowed_tile_ids.contains(&payload.id);
    let released: Vec<Wfc2dSlotsModification> = base
        .slots
        .iter()
        .filter(|slot| pinned(slot) || allowed(slot))
        .map(|slot| Wfc2dSlotsModification {
            id: slot.id.clone(),
            patch: Wfc2dSlotPatch {
                pinned_tile_id: pinned(slot).then_some(Wfc2dOptionalText { value: None }),
                allowed_tile_ids: allowed(slot).then(|| slot.allowed_tile_ids.iter().filter(|id| **id != payload.id).cloned().collect()),
                ..Default::default()
            },
        })
        .collect();
    let pins = base.slots.iter().filter(|slot| pinned(slot)).count();
    let narrowed = base.slots.iter().filter(|slot| allowed(slot)).count();
    let cascaded = orphaned_rules.len() + pins + narrowed;
    let outcome = protocol::MutationOutcome::new(Wfc2dDiff { tiles: Wfc2dTilesDelta::removal(&base.tiles, base.tiles.iter().position(|row| protocol::list_delta::Keyed::key(row) == payload.id.clone()).unwrap_or(usize::MAX)), rules: Wfc2dRulesDelta::removals(&base.rules, &base.rules.iter().enumerate().filter(|(_, row)| orphaned_rules.clone().contains(&protocol::list_delta::Keyed::key(*row))).map(|(index, _)| index).collect::<Vec<_>>()), slots: Wfc2dSlotsDelta { modified: released.clone(), ..Default::default() }, ..Default::default() });
    if cascaded == 0 {
        outcome
    } else {
        outcome.info("mutation.cascade", format!("Deleting tile \"{}\" also removed {} rule(s), released {} pin(s) and narrowed {} restriction(s).", payload.id, orphaned_rules.len(), pins, narrowed))
    }
}
