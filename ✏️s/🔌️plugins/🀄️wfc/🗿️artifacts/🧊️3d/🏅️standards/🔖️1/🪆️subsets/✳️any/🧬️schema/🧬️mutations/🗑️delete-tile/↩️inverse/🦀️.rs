//! ↩️ Inverse for `DeleteTile` — recreates the tile, then every rule the delete cascaded away at its
//! own BASE position, then every pin it released and every restriction it narrowed — each a single step of this same vocabulary.

use crate::standards::v1::subsets::any::schema::mutations::create_rule::create_rule;
use crate::standards::v1::subsets::any::schema::mutations::create_tile::create_tile;
use crate::standards::v1::subsets::any::schema::mutations::pin_slot::pin_slot;
use crate::standards::v1::subsets::any::schema::mutations::restrict_slot::restrict_slot;
use crate::schema::snapshot::Wfc3dSnapshot;

pub fn inverse<Op>(payload: &super::DeleteTile, base: &Wfc3dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::create_rule::CreateRule> + From<crate::standards::v1::subsets::any::schema::mutations::create_tile::CreateTile> + From<crate::standards::v1::subsets::any::schema::mutations::pin_slot::PinSlot> + From<crate::standards::v1::subsets::any::schema::mutations::restrict_slot::RestrictSlot>,
{
    Ok((|| {
    let Some(index) = base.tiles.iter().position(|tile| tile.id == payload.id) else {
        return Vec::new();
    };
    let mut restore = vec![create_tile(index, base.tiles[index].clone())];
    for (rule_index, rule) in base.rules.iter().enumerate() {
        if rule.tile_a_id == payload.id || rule.tile_b_id == payload.id {
            restore.push(create_rule(rule_index, rule.clone()));
        }
    }
    for slot in &base.slots {
        if slot.pinned_tile_id.as_deref() == Some(payload.id.as_str()) {
            restore.push(pin_slot(slot.id.clone(), payload.id.clone()));
        }
        if slot.restricted_tile_ids.contains(&payload.id) {
            restore.push(restrict_slot(slot.id.clone(), slot.restricted_tile_ids.clone()));
        }
    }
    restore.reverse();
    restore

    })())
}
