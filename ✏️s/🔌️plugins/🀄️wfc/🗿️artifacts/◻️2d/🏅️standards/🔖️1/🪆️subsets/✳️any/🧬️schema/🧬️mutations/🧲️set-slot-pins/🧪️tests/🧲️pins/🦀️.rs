//! 🧪️ The packed pins of `set-slot-pins`, on the largest admitted document.

use crate::mutations::Wfc2dMutation;
use crate::schema::mutations::set_slot_pins::pinning;

/// 📌️ One packed operation that pins the slots at these positions.
fn pin_at(base: &Wfc2dSnapshot, positions: impl IntoIterator<Item = usize>, tile: &str) -> Wfc2dMutation {
    pinning(base, positions.into_iter().map(|at| (at, Some(tile)))).expect("packs")
}
use crate::schema::snapshot::{pack_slot_words, unpack_slot_words, Wfc2dSlot, Wfc2dSnapshot};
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
}

#[test]
fn the_largest_document_is_pinned_by_one_operation_and_restored_by_one() {
    let law = law();
    let mut base: Wfc2dSnapshot = crate::examples::two_room_corridor::document();
    let slot = base.slots[0].clone();
    let count = law["largeSlots"].as_u64().unwrap() as usize;
    base.slots = (0..count).map(|index| Wfc2dSlot { id: format!("slot-{index:05}"), pinned_tile_id: None, allowed_tile_ids: Vec::new(), ..slot.clone() }).collect();
    base.edges.clear();
    let tiles: Vec<String> = base.tiles.iter().take(2).map(|tile| tile.id.clone()).collect();
    let operation: Wfc2dMutation = pinning(&base, (0..count).map(|index| (index, Some(tiles[index % 2].as_str())))).expect("packs");
    assert!(operation.encode_op().expect("encodes").len() <= law["largestOperationBytes"].as_u64().unwrap() as usize);
    let inverse = <Wfc2dMutation as ColdMutation<Wfc2dSnapshot>>::inverse(&operation, &base).expect("inverse");
    assert_eq!(inverse.len(), 1);
    let pinned = vcs::apply_mutation(&base, &operation).expect("applies").0;
    assert!(pinned.slots.iter().all(|slot| slot.pinned_tile_id.is_some()));
    assert_eq!(vcs::apply_mutation(&pinned, &inverse[0]).expect("undoes").0, base);
}

#[test]
fn undo_and_redo_touch_only_the_slots_of_the_operation() {
    let law = law();
    let users = &law["twoUsers"];
    let mut base: Wfc2dSnapshot = crate::examples::two_room_corridor::document();
    let slot = base.slots[0].clone();
    base.slots = (0..users["slots"].as_u64().unwrap()).map(|index| Wfc2dSlot { id: format!("slot-{index}"), pinned_tile_id: None, allowed_tile_ids: Vec::new(), ..slot.clone() }).collect();
    base.edges.clear();
    let positions = |key: &str| users[key].as_array().unwrap().iter().map(|at| at.as_u64().unwrap() as usize).collect::<Vec<_>>();
    let apply = |document: &Wfc2dSnapshot, operation: &Wfc2dMutation| vcs::apply_mutation(document, operation).expect("applies").0;
    let pins = |document: &Wfc2dSnapshot| (0..users["slots"].as_u64().unwrap()).map(|index| document.slots.iter().find(|slot| slot.id == format!("slot-{index}")).and_then(|slot| slot.pinned_tile_id.clone())).collect::<Vec<_>>();
    let expected = |key: &str| users[key].as_array().unwrap().iter().map(|pin| pin.as_str().map(str::to_string)).collect::<Vec<_>>();
    let operation = pin_at(&base, positions("first"), "corridor");
    let undo = <Wfc2dMutation as ColdMutation<Wfc2dSnapshot>>::inverse(&operation, &base).expect("inverse");
    let mut document = apply(&apply(&base, &operation), &pin_at(&base, positions("second"), "room"));
    let deleted = format!("slot-{}", users["deleted"].as_u64().unwrap());
    document.slots.retain(|slot| slot.id != deleted);
    let undone = undo.iter().rev().fold(document, |document, step| apply(&document, step));
    assert_eq!(pins(&undone), expected("afterUndo"));
    assert_eq!(pins(&apply(&undone, &operation)), expected("afterRedo"));
}

#[test]
fn a_packed_pin_applies_every_possible_target_and_counts_the_stale_ones() {
    let mut base: Wfc2dSnapshot = crate::examples::two_room_corridor::document();
    let slot = base.slots[0].clone();
    let (tile, other) = (base.tiles[0].id.clone(), base.tiles[1].id.clone());
    base.slots = (0..4).map(|index| Wfc2dSlot { id: format!("slot-{index}"), pinned_tile_id: None, allowed_tile_ids: Vec::new(), ..slot.clone() }).collect();
    base.edges.clear();
    let operation = pin_at(&base, 0..4, &tile);
    let mut stale = base.clone();
    stale.slots[1].allowed_tile_ids = vec![other];
    stale.slots.remove(2);
    let outcome = <Wfc2dMutation as ColdMutation<Wfc2dSnapshot>>::diff(&operation, &stale);
    assert_eq!(outcome.messages().iter().map(|message| message.code.0.as_str()).collect::<Vec<_>>(), ["mutation.partial"]);
    let after = vcs::apply_mutation(&stale, &operation).expect("applies the rest").0;
    assert_eq!(after.slots.iter().map(|slot| slot.pinned_tile_id.is_some()).collect::<Vec<_>>(), [true, false, true]);
    assert!(<Wfc2dMutation as ColdMutation<Wfc2dSnapshot>>::diff(&operation, &base).messages().is_empty());
}

#[test]
fn an_edit_too_large_to_name_its_slots_is_stored_by_position_and_refuses_a_changed_layout_as_a_whole() {
    let mut base: Wfc2dSnapshot = crate::examples::two_room_corridor::document();
    let slot = base.slots[0].clone();
    let tile = base.tiles[0].id.clone();
    base.slots = (0..20_000).map(|index| Wfc2dSlot { id: format!("slot-{index:05}"), pinned_tile_id: None, allowed_tile_ids: Vec::new(), ..slot.clone() }).collect();
    base.edges.clear();
    let Wfc2dMutation::SetSlotPins(named) = pin_at(&base, 0..4, &tile) else { panic!("set-slot-pins") };
    assert!(named.layout.is_empty() && named.slots.len() == 4);
    let large = pin_at(&base, 0..20_000, &tile);
    let Wfc2dMutation::SetSlotPins(positional) = &large else { panic!("set-slot-pins") };
    assert!(positional.slots.is_empty() && !positional.layout.is_empty());
    let mut changed = base.clone();
    changed.slots.pop();
    let outcome = <Wfc2dMutation as ColdMutation<Wfc2dSnapshot>>::diff(&large, &changed);
    assert_eq!(outcome.messages().iter().map(|message| message.code.0.as_str()).collect::<Vec<_>>(), ["mutation.partial"]);
}
