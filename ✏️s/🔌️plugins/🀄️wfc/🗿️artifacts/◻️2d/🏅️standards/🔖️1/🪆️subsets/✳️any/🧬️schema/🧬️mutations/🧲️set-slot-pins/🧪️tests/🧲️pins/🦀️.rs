//! 🧪️ The packed pins of `set-slot-pins`, on the largest admitted document.

use crate::mutations::{set_slot_pins, Wfc2dMutation};
use crate::schema::snapshot::{pack_slot_words, slot_layout_digest, unpack_slot_words, Wfc2dSlot, Wfc2dSnapshot};
use protocol::{ColdMutation, OpBinary};

fn law() -> serde_json::Value {
    serde_json::from_str(include_str!("../🧫️fixtures/📏️packed-slots.json")).expect("packed slot law")
}

#[test]
fn packed_words_match_the_law() {
    let law = law();
    let words: Vec<u16> = law["words"].as_array().unwrap().iter().map(|word| word.as_u64().unwrap() as u16).collect();
    assert_eq!(pack_slot_words(&words), law["packed"].as_str().unwrap());
    assert_eq!(unpack_slot_words(law["packed"].as_str().unwrap(), words.len()), Some(words.clone()));
    assert_eq!(unpack_slot_words(law["packed"].as_str().unwrap(), words.len() + 1), None);
    assert_eq!(slot_layout_digest(&crate::examples::two_room_corridor::document()).len(), law["layout"].as_str().unwrap().len());
}

#[test]
fn the_largest_document_is_pinned_by_one_operation_and_restored_by_one() {
    let law = law();
    let mut base: Wfc2dSnapshot = crate::examples::two_room_corridor::document();
    let slot = base.slots[0].clone();
    let count = law["largeSlots"].as_u64().unwrap() as usize;
    base.slots = (0..count).map(|index| Wfc2dSlot { id: format!("slot-{index:05}"), pinned_tile_id: None, allowed_tile_ids: Vec::new(), ..slot.clone() }).collect();
    base.edges.clear();
    let operation: Wfc2dMutation = set_slot_pins(slot_layout_digest(&base), pack_slot_words(&(0..count).map(|index| (index % 2) as u16).collect::<Vec<_>>()));
    assert!(operation.encode_op().expect("encodes").len() <= law["largestOperationBytes"].as_u64().unwrap() as usize);
    let inverse = <Wfc2dMutation as ColdMutation<Wfc2dSnapshot>>::inverse(&operation, &base).expect("inverse");
    assert_eq!(inverse.len(), 1);
    let pinned = vcs::apply_mutation(&base, &operation).expect("applies").0;
    assert!(pinned.slots.iter().all(|slot| slot.pinned_tile_id.is_some()));
    assert_eq!(vcs::apply_mutation(&pinned, &inverse[0]).expect("undoes").0, base);
}
