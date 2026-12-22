//! 🔺️ Sparse diff builder for `DeleteTile` — removes the id from `tiles`, drops every rule naming
//! it, releases every slot pinned to it and strikes it from every slot restriction (a patch per affected slot).

use crate::diff::{Wfc3dDiff, Wfc3dOptionalText, Wfc3dSlotPatch, Wfc3dRulesDelta, Wfc3dSlotsDelta, Wfc3dSlotsModification, Wfc3dTilesDelta};
use crate::schema::snapshot::Wfc3dSnapshot;

pub fn diff(payload: &super::DeleteTile, base: &Wfc3dSnapshot) -> protocol::MutationOutcome<Wfc3dDiff> {
    if !base.tiles.iter().any(|tile| tile.id == payload.id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Tile \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    }
    let rules_removed: Vec<String> = base.rules.iter().filter(|rule| rule.tile_a_id == payload.id || rule.tile_b_id == payload.id).map(|rule| rule.id.clone()).collect();
    let mut cascaded_pins = 0;
    let mut cascaded_restrictions = 0;
    let mut released: Vec<Wfc3dSlotsModification> = Vec::new();
    for slot in &base.slots {
        let pinned = slot.pinned_tile_id.as_deref() == Some(payload.id.as_str());
        let restricted = slot.restricted_tile_ids.contains(&payload.id);
        cascaded_pins += usize::from(pinned);
        cascaded_restrictions += usize::from(restricted);
        if pinned || restricted {
            let patch = Wfc3dSlotPatch {
                pinned_tile_id: pinned.then_some(Wfc3dOptionalText { value: None }),
                restricted_tile_ids: restricted.then(|| slot.restricted_tile_ids.iter().filter(|id| **id != payload.id).cloned().collect()),
                ..Default::default()
            };
            released.push(Wfc3dSlotsModification { id: slot.id.clone(), patch });
        }
    }
    let cascaded_rules = rules_removed.len();
    let outcome = protocol::MutationOutcome::new(Wfc3dDiff { tiles: Wfc3dTilesDelta::removal(&base.tiles, base.tiles.iter().position(|row| protocol::list_delta::Keyed::key(row) == payload.id.clone()).unwrap_or(usize::MAX)), rules: Wfc3dRulesDelta::removals(&base.rules, &base.rules.iter().enumerate().filter(|(_, row)| rules_removed.contains(&protocol::list_delta::Keyed::key(*row))).map(|(index, _)| index).collect::<Vec<_>>()), slots: Wfc3dSlotsDelta { modified: released, ..Default::default() }, ..Default::default() });
    if cascaded_rules == 0 && cascaded_pins == 0 && cascaded_restrictions == 0 {
        outcome
    } else {
        outcome.info("mutation.cascade", format!("Deleting tile \"{}\" also removed {cascaded_rules} rule(s) and released {cascaded_pins} slot pin(s) and narrowed {cascaded_restrictions} slot restriction(s).", payload.id))
    }
}
