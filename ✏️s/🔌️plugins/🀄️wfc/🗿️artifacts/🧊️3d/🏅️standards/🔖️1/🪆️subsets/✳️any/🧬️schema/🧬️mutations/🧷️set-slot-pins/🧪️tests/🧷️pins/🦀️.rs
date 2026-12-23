use crate::mutations::Wfc3dMutation;
use crate::standards::v1::subsets::any::schema::mutations::set_slot_pins::pinning;
use crate::schema::snapshot::Wfc3dSnapshot;
use protocol::{ColdMutation, OpBinary};
use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, unpack_slot_words};

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/📏️packed-slots.json")).expect("packed slot law")
}

#[test]
fn packed_words_and_layout_match_the_law() {
    let law = law();
    let words: Vec<u16> = law["words"].as_array().unwrap().iter().map(|word| word.as_u64().unwrap() as u16).collect();
    assert_eq!(pack_slot_words(&words), law["packed"].as_str().unwrap());
    assert_eq!(unpack_slot_words(law["packed"].as_str().unwrap(), words.len()), Some(words.clone()));
    assert_eq!(unpack_slot_words(law["packed"].as_str().unwrap(), words.len() + 1), None);
}

#[test]
fn the_largest_document_is_pinned_by_one_operation_and_restored_by_one() {
    let law = law();
    let mut base: Wfc3dSnapshot = crate::examples::two_room_corridor::snapshot();
    let slot = base.slots[0].clone();
    let count = law["largeSlots"].as_u64().unwrap() as usize;
    base.slots = (0..count).map(|index| crate::schema::snapshot::Slot3d { id: format!("slot-{index:05}"), pinned_tile_id: None, restricted_tile_ids: Vec::new(), ..slot.clone() }).collect();
    let tiles = [base.tiles[0].id.clone(), base.tiles[1].id.clone()];
    let operation: Wfc3dMutation = pinning(&base, (0..count).map(|index| (index, Some(tiles[index % 2].as_str())))).expect("packs");
    let Wfc3dMutation::SetSlotPins(payload) = &operation else { panic!("a pin operation") };
    assert!(payload.slots.is_empty() && !payload.layout.is_empty(), "too many to name");
    assert!(operation.encode_op().expect("encodes").len() <= law["largestOperationBytes"].as_u64().unwrap() as usize);
    let inverse = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::inverse(&operation, &base).expect("inverse");
    assert_eq!(inverse.len(), 1);
    let pinned = vcs::apply_mutation(&base, &operation).expect("applies").0;
    assert!(pinned.slots.iter().all(|slot| slot.pinned_tile_id.is_some()));
    assert_eq!(vcs::apply_mutation(&pinned, &inverse[0]).expect("undoes").0, base);
}

/// 👥️ A named operation applies every slot that still takes its pin and counts the others, whatever made them stale.
#[test]
fn stale_slots_are_skipped_and_counted() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/👥️stale-slots.json")).expect("stale slot law");
    let strings = |value: &serde_json::Value| -> Vec<String> { value.as_array().unwrap().iter().map(|item| item.as_str().unwrap().to_string()).collect() };
    let mut base: Wfc3dSnapshot = crate::examples::two_room_corridor::snapshot();
    let slot = base.slots[0].clone();
    base.slots = strings(&law["slots"]).into_iter().map(|id| crate::schema::snapshot::Slot3d { id, pinned_tile_id: None, restricted_tile_ids: Vec::new(), ..slot.clone() }).collect();
    let tile = law["tile"].as_str().unwrap().to_string();
    let operation: Wfc3dMutation = pinning(&base, (0..base.slots.len()).map(|at| (at, Some(tile.as_str())))).expect("packs");
    for case in law["cases"].as_array().unwrap() {
        let mut document = base.clone();
        match case["change"].as_str().unwrap() {
            "delete-slot" => document.slots.retain(|slot| slot.id != case["target"].as_str().unwrap()),
            "delete-tile" => document.tiles.retain(|declared| declared.id != case["target"].as_str().unwrap()),
            "restrict" => document.slots.iter_mut().filter(|slot| slot.id == case["target"].as_str().unwrap()).for_each(|slot| slot.restricted_tile_ids = strings(&case["allowed"])),
            "none" => {}
            other => panic!("unknown change {other}"),
        }
        let (patch, messages) = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::diff(&operation, &document).into_parts();
        assert_eq!(patch.slots.modified.iter().map(|row| row.id.clone()).collect::<Vec<_>>(), strings(&case["pinned"]), "{case}");
        let skipped = case["skipped"].as_u64().unwrap();
        assert_eq!(messages.iter().map(|message| message.code.0.as_str()).collect::<Vec<_>>(), if skipped > 0 { vec!["mutation.partial"] } else { Vec::new() }, "{case}");
        if skipped > 0 {
            assert!(messages[0].message.starts_with(&format!("Skipped {skipped} of {} slots", base.slots.len())), "{case}: {}", messages[0].message);
        }
    }
}

/// 👥️ Undo and redo replay the log without or with a step: a second user's pins elsewhere stay, on a slot they deleted the
/// step skips, and the order of delivery does not matter.
#[test]
fn a_second_users_edits_survive_replay_without_the_first_users_step() {
    let mut base: Wfc3dSnapshot = crate::examples::two_room_corridor::snapshot();
    let slot = base.slots[0].clone();
    base.slots = (0..6).map(|index| crate::schema::snapshot::Slot3d { id: format!("slot-{index}"), pinned_tile_id: None, restricted_tile_ids: Vec::new(), ..slot.clone() }).collect();
    let tiles = [base.tiles[0].id.clone(), base.tiles[1].id.clone()];
    let first: Wfc3dMutation = pinning(&base, [0, 1, 2].map(|at| (at, Some(tiles[0].as_str())))).expect("packs");
    let second: Wfc3dMutation = pinning(&base, [3, 4].map(|at| (at, Some(tiles[1].as_str())))).expect("packs");
    let replay = |operations: &[&Wfc3dMutation], deleted: &str| {
        let mut document = base.clone();
        document.slots.retain(|slot| slot.id != deleted);
        operations.iter().fold(document, |document, operation| vcs::apply_mutation(&document, *operation).expect("applies").0)
    };
    let pins = |document: &Wfc3dSnapshot| document.slots.iter().filter_map(|slot| slot.pinned_tile_id.as_ref().map(|tile| (slot.id.clone(), tile.clone()))).collect::<Vec<_>>();
    let theirs = vec![("slot-3".to_string(), tiles[1].clone()), ("slot-4".to_string(), tiles[1].clone())];
    assert_eq!(pins(&replay(&[&second], "slot-1")), theirs);
    let redone = pins(&replay(&[&first, &second], "slot-1"));
    assert_eq!(redone, pins(&replay(&[&second, &first], "slot-1")));
    assert_eq!(redone.len(), 4);
}
