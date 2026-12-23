//! 🧪️ The mutation vocabulary — roster, canonical ordering and op-codec laws.

use crate::mutations::{ordered_index, Wfc2dMutation, KINDS};

/// 🏷️ `KINDS` is exactly the enum's declaration order — the framework never parses Rust, so this is
/// what keeps the catalog, the grammar keyword list and the binary tag order honest against it.
#[test]
fn kinds_are_the_declared_roster() {
    assert_eq!(KINDS.len(), 25);
    assert_eq!(KINDS[0], "change-seed");
    assert_eq!(KINDS[14], "delete-rule");
    assert_eq!(KINDS[16], "set-slot-positions");
    assert_eq!(KINDS[19], "change-edge-relation");
    assert_eq!(KINDS[20], "change-solver");
    assert_eq!(KINDS[21], "restrict-slot");
    assert_eq!(KINDS[22], "set-slot-pins");
    assert_eq!(KINDS[23], "replace-content");
    assert_eq!(KINDS[24], "set-slot-restrictions");
    let mut sorted = KINDS.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), KINDS.len(), "every kind appears once");
}

/// 🔢 `ordered_index` is the sorted insertion position, which is what makes a create/delete pair
/// point-invertible: the position is a pure function of the id set, never of call order.
#[test]
fn ordered_index_is_the_sorted_position() {
    let ids = ["b", "d", "f"];
    assert_eq!(ordered_index(&ids, "a", |id| id), 0);
    assert_eq!(ordered_index(&ids, "c", |id| id), 1);
    assert_eq!(ordered_index(&ids, "e", |id| id), 2);
    assert_eq!(ordered_index(&ids, "z", |id| id), 3);
}

/// ⚡️ Every kind round-trips through its single-line text op and its binary tag.
#[test]
fn every_mutation_round_trips_through_both_op_codecs() {
    let document = crate::examples::two_room_corridor::document();
    let mutations: Vec<Wfc2dMutation> = vec![
        crate::mutations::change_seed(99),
        crate::mutations::create_slot(crate::schema::snapshot::Wfc2dSlot { id: "room-c".into(), x: 6.0, y: 0.0, width: 2.0, height: 2.0, pinned_tile_id: None, allowed_tile_ids: vec!["room".into()] }),
        crate::mutations::delete_slot("room-b".into()),
        crate::mutations::move_slot("room-a".into(), 1.0, 2.0),
        crate::mutations::resize_slot("room-a".into(), 3.0, 4.0),
        crate::mutations::connect_slots(crate::schema::snapshot::Wfc2dSlotEdge { id: "edge-x".into(), from_slot_id: "room-a".into(), to_slot_id: "room-b".into(), relation: "adjacent".into() }),
        crate::mutations::disconnect_slots("edge-a-corridor".into()),
        crate::mutations::pin_slot("room-a".into(), "room".into()),
        crate::mutations::unpin_slot("room-a".into()),
        crate::mutations::create_tile(document.tiles[0].clone()),
        crate::mutations::delete_tile("room".into()),
        crate::mutations::change_tile_weight("room".into(), 5.0),
        crate::mutations::change_tile_media("room".into(), document.tiles[0].media.clone()),
        crate::mutations::create_rule(document.rules[0].clone()),
        crate::mutations::delete_rule("rule-room-room".into()),
        crate::mutations::drag_slots(vec!["room-a".into(), "room-b".into()], 1.5, -0.5),
        crate::mutations::set_slot_positions(vec![crate::mutations::Wfc2dSlotPosition { id: "room-b".into(), x: 3.0, y: 1.25 }, crate::mutations::Wfc2dSlotPosition { id: "room-a".into(), x: -1.0, y: 0.0 }]),
        crate::mutations::change_tile_label("room".into(), Some("Room".into())),
        crate::mutations::change_rule("rule-room-room".into(), "room".into(), "room".into(), Some("above".into()), false),
        crate::mutations::change_edge_relation("edge-a-corridor".into(), "above".into()),
        crate::schema::mutations::change_solver::change_solver(document.solver),
        crate::mutations::restrict_slot("room-a".into(), vec!["room".into(), "corridor".into()]),
        crate::mutations::restrict_slot("room-b".into(), Vec::new()),
        crate::mutations::set_slot_pins(vec!["room-a".into(), "room-b".into()], vec!["room".into()], crate::schema::snapshot::pack_slot_words(&[0, 0xffff]), String::new()),
        crate::mutations::replace_content(crate::schema::mutations::replace_content::Wfc2dContent::of(&document)),
        crate::mutations::set_slot_restrictions(vec!["room-a".into(), "room-b".into()], vec!["room".into()], crate::schema::mutations::set_slot_restrictions::pack_tile_sets(&[vec![0], Vec::new()]), crate::schema::snapshot::pack_slot_words(&[0, 1]), String::new()),
    ];
    assert_eq!(mutations.len(), KINDS.len() + 1);
    for mutation in &mutations {
        let targets: &dyn store::ArtifactOperationTargets = mutation;
        let authored = protocol::Mutation::<crate::schema::snapshot::Wfc2dSnapshot>::conflict_target(mutation);
        assert_eq!(targets.len(), authored.len());
        for (index, text) in authored.iter().enumerate() {
            let mut bytes = vec![0; targets.segment_len(index).unwrap()];
            assert_eq!(targets.read_segment(index, 0, &mut bytes).unwrap(), text.len());
            assert_eq!(bytes, text.as_bytes());
        }
        let line = protocol::OpText::print_op(mutation);
        let parsed: Wfc2dMutation = protocol::OpText::parse_op(&line).expect("mutation line parses");
        assert_eq!(&parsed, mutation, "text op round trip failed for {line}");
        let bytes = protocol::OpBinary::encode_op(mutation).expect("mutation encodes");
        let decoded: Wfc2dMutation = protocol::OpBinary::decode_op(&bytes).expect("mutation decodes");
        assert_eq!(&decoded, mutation, "binary op round trip failed for {line}");
    }
    dsl::os_dsl::original_receiving::check_receiving_round_trip(&mutations).expect("original history receives authored mutation bytes");
}
