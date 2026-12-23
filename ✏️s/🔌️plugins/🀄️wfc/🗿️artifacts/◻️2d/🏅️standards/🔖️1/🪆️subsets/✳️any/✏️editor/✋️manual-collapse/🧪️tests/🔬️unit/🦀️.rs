//! 🧪️ Manual collapse against the language-agnostic fixture `🧫️fixtures/✋️manual-collapse.json`, which `🟦️.ts` checks with an independent model.

use super::*;

#[test]
fn every_manual_collapse_case_reaches_the_fixture_state() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/✋️manual-collapse.json")).expect("fixture");
    let document: Wfc2dSnapshot = semio_framework_pack_json::from_json_str(&fixture["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("document");
    let list = |value: &serde_json::Value| value.as_array().map(|items| items.iter().map(|item| item.as_str().unwrap().to_string()).collect::<Vec<_>>()).unwrap_or_default();
    for case in fixture["cases"].as_array().unwrap() {
        let ids = list(&case["ids"]);
        let mutations = match case["action"].as_str().unwrap() {
            "pin" => pin_slots(&document, &ids, case["tile"].as_str().unwrap()).unwrap_or_else(|barring| {
                assert_eq!(barring as u64, case["refused"].as_u64().unwrap(), "{}", case["name"]);
                Vec::new()
            }),
            "restrict" => restrict_slots(&document, &ids, &list(&case["tiles"])),
            "release" => release_slots(&document, &ids),
            "keep" => keep_slots(&document, &ids, &case["shown"].as_object().unwrap().iter().map(|(slot, tile)| (slot.clone(), tile.as_str().unwrap().to_string())).collect()),
            other => panic!("unknown action {other}"),
        };
        assert_eq!(mutations.len() as u64, case["steps"].as_u64().unwrap(), "{}", case["name"]);
        let after = mutations.iter().fold(document.clone(), |state, mutation| protocol::apply_mutation(&state, mutation).expect("apply").0);
        for slot in &after.slots {
            let expected = &case["after"][&slot.id];
            assert_eq!(slot.pinned_tile_id.as_deref(), expected["pinnedTileId"].as_str(), "{} {}", case["name"], slot.id);
            assert_eq!(slot.allowed_tile_ids, list(&expected["allowedTileIds"]), "{} {}", case["name"], slot.id);
        }
    }
}

#[test]
fn a_large_selection_is_one_packed_row_per_kind_and_undoes_exactly() {
    let mut document = crate::examples::two_room_corridor::document();
    let slot = document.slots[0].clone();
    let tile = document.tiles[0].id.clone();
    document.slots = (0..20_000).map(|index| crate::schema::snapshot::Wfc2dSlot { id: format!("slot-{index:05}"), pinned_tile_id: (index % 2 == 0).then(|| tile.clone()), allowed_tile_ids: Vec::new(), ..slot.clone() }).collect();
    document.edges.clear();
    let ids: Vec<String> = document.slots.iter().map(|slot| slot.id.clone()).collect();
    let restrict = super::restrict_slots(&document, &ids, &[tile.clone()]);
    assert_eq!(restrict.len(), 2);
    let mut narrowed = document.clone();
    let mut undo = Vec::new();
    for row in &restrict {
        undo.push(crate::mutations::inverse_wfc2d_mutation(&narrowed, row).expect("inverse"));
        narrowed = vcs::apply_mutation(&narrowed, row).expect("restricts").0;
    }
    assert!(narrowed.slots.iter().all(|slot| slot.pinned_tile_id.is_none() && slot.allowed_tile_ids == [tile.clone()]));
    let released = super::release_slots(&narrowed, &ids);
    assert_eq!(released.len(), 1);
    for steps in undo.iter().rev() {
        for step in steps.iter().rev() {
            narrowed = vcs::apply_mutation(&narrowed, step).expect("undoes").0;
        }
    }
    assert_eq!(narrowed, document);
}

#[test]
fn no_mutation_pins_a_tile_the_restriction_excludes() {
    let mut document = crate::examples::two_room_corridor::document();
    let (slot, tile, other) = (document.slots[0].id.clone(), document.tiles[0].id.clone(), document.tiles[1].id.clone());
    document.slots[0].pinned_tile_id = None;
    document.slots[0].allowed_tile_ids = vec![other];
    let mut pins = vec![crate::schema::mutations::set_slot_pins::KEEP_PIN; document.slots.len()];
    pins[0] = 0;
    for row in [crate::mutations::pin_slot(slot.clone(), tile.clone()), crate::mutations::set_slot_pins(crate::schema::snapshot::slot_layout_digest(&document), crate::schema::snapshot::pack_slot_words(&pins))] {
        assert!(vcs::apply_mutation(&document, &row).map_or(true, |(after, _)| after == document));
    }
    assert_eq!(super::pin_slots(&document, &[slot], &tile), Err(1));
}
