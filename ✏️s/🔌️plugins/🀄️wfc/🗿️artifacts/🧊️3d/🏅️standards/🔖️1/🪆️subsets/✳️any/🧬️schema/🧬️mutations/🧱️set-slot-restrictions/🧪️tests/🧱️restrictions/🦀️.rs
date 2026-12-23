use super::{pack_tile_sets, unpack_tile_sets};
use crate::mutations::Wfc3dMutation;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::restricting;
use crate::schema::snapshot::Wfc3dSnapshot;
use protocol::{ColdMutation, OpBinary};

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/📏️packed-sets.json")).expect("packed set law")
}

#[test]
fn packed_tile_sets_match_the_law() {
    let law = law();
    let sets: Vec<Vec<u16>> = serde_json::from_value(law["sets"].clone()).expect("sets");
    assert_eq!(pack_tile_sets(&sets), law["packedSets"].as_str().unwrap());
    assert_eq!(unpack_tile_sets(law["packedSets"].as_str().unwrap()), Some(sets));
    assert_eq!(unpack_tile_sets(law["truncatedSets"].as_str().unwrap()), None);
}

#[test]
fn the_largest_document_is_restricted_by_one_operation_and_restored_by_one() {
    let law = law();
    let mut base: Wfc3dSnapshot = crate::examples::two_room_corridor::snapshot();
    let slot = base.slots[0].clone();
    let tile = base.tiles[0].id.clone();
    let count = law["largeSlots"].as_u64().unwrap() as usize;
    base.slots = (0..count).map(|index| crate::schema::snapshot::Slot3d { id: format!("slot-{index:05}"), pinned_tile_id: None, restricted_tile_ids: if index % 3 == 0 { vec![tile.clone()] } else { Vec::new() }, ..slot.clone() }).collect();
    let room = [base.tiles[1].id.clone()];
    let operation: Wfc3dMutation = restricting(&base, (0..count).map(|index| (index, room.as_slice()))).expect("packs");
    assert!(operation.encode_op().expect("encodes").len() <= law["largestOperationBytes"].as_u64().unwrap() as usize);
    let inverse = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::inverse(&operation, &base).expect("inverse");
    assert_eq!(inverse.len(), 1);
    let restricted = vcs::apply_mutation(&base, &operation).expect("applies").0;
    assert!(restricted.slots.iter().all(|slot| slot.restricted_tile_ids.len() == 1));
    assert_eq!(vcs::apply_mutation(&restricted, &inverse[0]).expect("undoes").0, base);
}

#[test]
fn deleting_a_tile_the_largest_document_uses_everywhere_stays_one_small_undo_step() {
    let mut base: Wfc3dSnapshot = crate::examples::two_room_corridor::snapshot();
    let slot = base.slots[0].clone();
    let tile = base.tiles[0].id.clone();
    base.slots = (0..65536).map(|index| crate::schema::snapshot::Slot3d { id: format!("slot-{index:05}"), pinned_tile_id: Some(tile.clone()), restricted_tile_ids: vec![tile.clone()], ..slot.clone() }).collect();
    let operation: Wfc3dMutation = crate::mutations::delete_tile(tile);
    let inverse = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::inverse(&operation, &base).expect("inverse");
    assert!(inverse.len() <= 3 + base.rules.len());
    let deleted = vcs::apply_mutation(&base, &operation).expect("applies").0;
    let restored = inverse.iter().rev().fold(deleted, |current, step| vcs::apply_mutation(&current, step).expect("undoes").0);
    assert_eq!(restored, base);
}

/// 📏️ Deleting a tile that is pinned and restricted in many slots is undone to exactly the document before, and redone.
#[test]
fn deleting_a_pinned_and_restricted_tile_is_undone_and_redone_exactly() {
    for count in [3, 40] {
        let mut base: Wfc3dSnapshot = crate::examples::two_room_corridor::snapshot();
        let slot = base.slots[0].clone();
        let (tile, other) = (base.tiles[0].id.clone(), base.tiles[1].id.clone());
        base.slots = (0..count).map(|index| crate::schema::snapshot::Slot3d { id: format!("slot-{index:02}"), pinned_tile_id: Some(tile.clone()), restricted_tile_ids: vec![tile.clone(), other.clone()], ..slot.clone() }).collect();
        let operation: Wfc3dMutation = crate::mutations::delete_tile(tile);
        let inverse = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::inverse(&operation, &base).expect("inverse");
        let deleted = vcs::apply_mutation(&base, &operation).expect("applies").0;
        let restored = inverse.iter().rev().fold(deleted.clone(), |current, step| vcs::apply_mutation(&current, step).expect("undoes").0);
        assert_eq!(restored, base, "{count}");
        assert_eq!(vcs::apply_mutation(&restored, &operation).expect("redoes").0, deleted, "{count}");
    }
}

/// 🚧️ A restriction that excludes a pin releases it, names it, and its undo returns both.
#[test]
fn a_packed_restriction_names_the_pin_it_releases() {
    let mut base: Wfc3dSnapshot = crate::examples::two_room_corridor::snapshot();
    let (corridor, room) = (base.tiles[0].id.clone(), base.tiles[1].id.clone());
    base.slots[1].pinned_tile_id = Some(corridor);
    let allowed = [room];
    let operation: Wfc3dMutation = restricting(&base, [(0, allowed.as_slice()), (1, allowed.as_slice())]).expect("packs");
    let (_, messages) = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::diff(&operation, &base).into_parts();
    assert_eq!(messages.iter().map(|message| message.code.0.as_str()).collect::<Vec<_>>(), vec!["mutation.cascade"]);
    let inverse = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::inverse(&operation, &base).expect("inverse");
    let after = vcs::apply_mutation(&base, &operation).expect("applies").0;
    assert_eq!(after.slots[1].pinned_tile_id, None);
    assert_eq!(inverse.iter().rev().fold(after, |current, step| vcs::apply_mutation(&current, step).expect("undoes").0), base);
}
