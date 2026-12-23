use super::{pack_tile_sets, unpack_tile_sets};
use crate::mutations::{set_slot_restrictions, Wfc3dMutation};
use crate::schema::snapshot::Wfc3dSnapshot;
use protocol::{ColdMutation, OpBinary};
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, slot_layout_digest};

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
    let operation: Wfc3dMutation = set_slot_restrictions(slot_layout_digest(&base), pack_tile_sets(&[vec![1]]), pack_slot_words(&vec![0; count]));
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
