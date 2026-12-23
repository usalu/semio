//! 🧪️ The mutation aggregate's own laws: the kind roster is honest against the enum, every verb is
//! approved, and EVERY kind's `inverse()` restores its pre-mutation document exactly.

use protocol::{ColdMutation, Mutation};
use crate::standards::v1::subsets::any::schema::mutations::*;
use crate::diff::Wfc3dDiff;
use crate::schema::snapshot::{Color, GraphRule, Slot3d, SlotEdge, Tile, TileMedia3d, Wfc3dSnapshot};
use protocol::SemanticMutation;
use semio_framework_test_fixtures::{fixture_path, fixture_text};
use vcs::apply_mutation;

//#region 🧸️Fixtures
/// 🧸️ The document every case in this file and every committed fixture quintet starts from — the
/// `two-room-corridor` example, so a reader can see the same three slots in the DSL asset.
pub fn fixture_base() -> Wfc3dSnapshot {
    crate::examples::two_room_corridor::snapshot()
}

/// 🧸️ The same document with `room-a` pinned, for the cases that need an existing pin to release.
pub fn fixture_base_pinned() -> Wfc3dSnapshot {
    let mut snapshot = fixture_base();
    let index = snapshot.slots.iter().position(|slot| slot.id == "room-a").expect("room-a exists");
    snapshot.slots[index].pinned_tile_id = Some("room".into());
    snapshot
}

/// 🚧️ `fixture_base` with `room-a` restricted to both tiles.
pub fn fixture_base_restricted() -> Wfc3dSnapshot {
    let mut snapshot = fixture_base();
    let index = snapshot.slots.iter().position(|slot| slot.id == "room-a").expect("room-a exists");
    snapshot.slots[index].restricted_tile_ids = vec!["corridor".into(), "room".into()];
    snapshot
}

/// 🧸️ Every committed case, as `(mutation directory, case directory, base, mutation)`. The fixture
/// generator and the aggregate round-trip law read the SAME table, so a case can never exist in one
/// and be missing from the other.
pub fn fixture_cases() -> Vec<(&'static str, &'static str, Wfc3dSnapshot, Wfc3dMutation)> {
    let stair = Tile { id: "stair".into(), label: Some("Stair".into()), weight: 1.0, media: crate::unit_wedge_media(Some(Color { r: 150, g: 150, b: 150, a: 255 })) };
    vec![
        ("🎲️change-seed", "🎲️reseeds", fixture_base(), change_seed(99)),
        ("⚙️change-solver", "⚙️retunes", fixture_base(), change_solver(crate::schema::snapshot::Wfc3dSolver::from_parts("mrv", Some(1000), "luby", Some(8), None, 3).unwrap())),
        (
            "🧩️create-slot",
            "🧩️inserts",
            fixture_base(),
            create_slot(crate::schema::snapshot::canonical_slot_index(&fixture_base(), "room-c"), Slot3d { id: "room-c".into(), x: 3.0, y: 0.0, z: 0.0, width: 1.0, height: 1.0, depth: 1.0, pinned_tile_id: None, restricted_tile_ids: Vec::new() }),
        ),
        ("🕳️delete-slot", "🕳️removes", fixture_base(), delete_slot("room-a".into())),
        ("🚚️move-slot", "🚚️lifts-room-b-one-storey", fixture_base(), move_slot("room-b".into(), 2.0, 1.0, 0.0)),
        ("📐️resize-slot", "📐️widens", fixture_base(), resize_slot("room-a".into(), 2.0, 1.0, 1.0)),
        (
            "🔗️connect-slots",
            "🔗️joins",
            fixture_base(),
            connect_slots(crate::schema::snapshot::canonical_edge_index(&fixture_base(), "edge-a-b"), SlotEdge { id: "edge-a-b".into(), from_slot_id: "room-a".into(), to_slot_id: "room-b".into(), relation: "beside".into() }),
        ),
        ("✂️disconnect-slots", "✂️severs", fixture_base(), disconnect_slots("edge-corridor-b".into())),
        ("📌️pin-slot", "📌️pins-room-a-to-the-room-tile", fixture_base(), pin_slot("room-a".into(), "room".into())),
        ("📍️unpin-slot", "📍️releases-the-pin-on-room-a", fixture_base_pinned(), unpin_slot("room-a".into())),
        ("🚧️restrict-slot", "🚧️narrows-room-a-to-the-room-tile", fixture_base(), restrict_slot("room-a".into(), vec!["room".into()])),
        ("🚧️restrict-slot", "🔓️lifts-the-restriction-on-room-a", fixture_base_restricted(), restrict_slot("room-a".into(), Vec::new())),
        ("🗑️delete-tile", "🧹️narrows-the-restriction-on-room-a", fixture_base_restricted(), delete_tile("corridor".into())),
        ("🀄️create-tile", "🀄️adds", fixture_base(), create_tile(crate::schema::snapshot::canonical_tile_index(&fixture_base(), "stair"), stair)),
        ("🗑️delete-tile", "🗑️drops", fixture_base(), delete_tile("corridor".into())),
        ("⚖️change-tile-weight", "⚖️raises", fixture_base(), change_tile_weight("room".into(), 5.0)),
        ("🖼️change-tile-media", "🖼️swaps", fixture_base(), change_tile_media("corridor".into(), crate::unit_wedge_media(Some(Color { r: 200, g: 200, b: 210, a: 255 })))),
        (
            "🚦️create-rule",
            "🚦️forbids",
            fixture_base(),
            create_rule(
                crate::schema::snapshot::canonical_rule_index(&fixture_base(), "rule-room-room"),
                GraphRule { id: "rule-room-room".into(), tile_a_id: "room".into(), tile_b_id: "room".into(), relation: Some("beside".into()), allowed: false },
            ),
        ),
        ("🚫️delete-rule", "🚫️drops", fixture_base(), delete_rule("rule-room-corridor".into())),
        ("✋️drag-slots", "✋️lifts-both-rooms-two-storeys", fixture_base(), drag_slots(vec!["room-a".into(), "room-b".into()], 0.5, 1.0, 2.0)),
        ("✋️drag-slots", "⚠️skips", fixture_base(), drag_slots(vec!["corridor".into(), "ghost".into()], -1.0, 0.0, 0.5)),
        ("🏷️change-tile-label", "🏷️relabels", fixture_base(), change_tile_label("room".into(), Some("Great Room".into()))),
        ("⛓️change-rule", "⛓️forbids-corridor", fixture_base(), change_rule("rule-room-corridor".into(), Some("beside".into()), false)),
        ("🔀️change-edge", "🔀️rewires", fixture_base(), change_edge("edge-corridor-b".into(), "room-b".into(), "corridor".into(), "above".into())),
        (
            "🎯️set-slot-positions",
            "🎯️sets",
            fixture_base(),
            set_slot_positions(vec![Wfc3dSlotPosition { id: "room-b".into(), x: 4.0, y: 0.0, z: 1.0 }, Wfc3dSlotPosition { id: "corridor".into(), x: 1.0, y: 2.0, z: 0.0 }]),
        ),
        ("🧷️set-slot-pins", "🧷️pins-the-whole-solution", fixture_base(), pins(&fixture_base(), [0, 1, 1])),
        ("🧷️set-slot-pins", "🔀️releases-a-pin-and-keeps-the-rest", fixture_base_kept(), pins(&fixture_base_kept(), [u16::MAX - 1, 0, u16::MAX])),
        ("🧱️set-slot-restrictions", "🧱️restricts-both-rooms", fixture_base(), rooms(&fixture_base())),
        ("🔁️replace-content", "🔁️loads-another-document", fixture_base(), loaded(&fixture_base())),
    ]
}

/// 🧷️ `fixture_base` after the whole solution was kept.
pub fn fixture_base_kept() -> Wfc3dSnapshot {
    let mut snapshot = fixture_base();
    snapshot.slots.iter_mut().for_each(|slot| slot.pinned_tile_id = Some(if slot.id == "corridor" { "corridor" } else { "room" }.into()));
    snapshot
}

/// 🗜️ The packed pin mutation over `base`'s own layout.
fn pins(base: &Wfc3dSnapshot, words: [u16; 3]) -> Wfc3dMutation {
    use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, slot_layout_digest};
    set_slot_pins(slot_layout_digest(base), pack_slot_words(&words))
}

/// 🔁️ A one-slot document with the room tile replacing everything `base` holds.
fn loaded(base: &Wfc3dSnapshot) -> Wfc3dMutation {
    let mut content = crate::standards::v1::subsets::any::schema::mutations::replace_content::Wfc3dContent::of(base);
    content.seed += 1;
    content.slots.truncate(1);
    content.slots[0].id = "hall".into();
    content.slots[0].pinned_tile_id = None;
    content.slots[0].restricted_tile_ids = vec!["room".into()];
    content.tiles.retain(|tile| tile.id == "room");
    content.edges.clear();
    content.rules.clear();
    crate::mutations::replace_content(content)
}

/// 🧱️ The packed restriction of both rooms to the room tile over `base`'s own layout.
fn rooms(base: &Wfc3dSnapshot) -> Wfc3dMutation {
    use semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::{pack_slot_words, slot_layout_digest};
    let room = base.tiles.iter().position(|tile| tile.id == "room").expect("room tile") as u16;
    let words: Vec<u16> = base.slots.iter().map(|slot| if slot.id == "corridor" { u16::MAX } else { 0 }).collect();
    crate::mutations::set_slot_restrictions(slot_layout_digest(base), crate::standards::v1::subsets::any::schema::mutations::set_slot_restrictions::pack_tile_sets(&[vec![room]]), pack_slot_words(&words))
}
//#endregion 🧸️Fixtures

//#region 🔖️Laws
/// 🏷️ Every variant's verb is in the framework's closed vocabulary, and `KINDS` is exactly the
/// enum's own roster — the framework never parses Rust, so this is what keeps the list honest.
#[test]
fn dispatch_registers_semantic_descriptors_with_approved_verbs() {
    for kind in Wfc3dMutation::kinds() {
        assert!(protocol::is_approved_verb(kind.verb), "verb '{}' must be in APPROVED_VERBS", kind.verb);
    }
    assert_eq!(Wfc3dMutation::kinds().len(), 25);
}

#[test]
fn the_kinds_constant_matches_the_dispatch_roster_in_declaration_order() {
    let declared: Vec<&str> = Wfc3dMutation::kinds().iter().map(|kind| kind.kind).collect();
    assert_eq!(declared, KINDS.to_vec());
}

/// ↩️ THE point-invertibility law: apply, then apply every step of `inverse()` (listed in undo order, so reversed), and the document is
/// byte-identical to what it was — for every one of the twenty-five kinds, including the two that
/// cascade.
#[test]
fn every_mutation_inverse_restores_its_own_base_exactly() {
    for (mutation_dir, case, base, mutation) in fixture_cases() {
        let (forward, _) = apply_mutation(&base, &mutation).unwrap_or_else(|error| panic!("{mutation_dir}/{case}: forward apply failed: {error}"));
        let mut restored = forward.clone();
        for back in mutation.inverse(&base).expect("valid retained mutation inverse fixture").into_iter().rev() {
            restored = apply_mutation(&restored, &back).unwrap_or_else(|error| panic!("{mutation_dir}/{case}: inverse apply failed: {error}")).0;
        }
        assert_eq!(restored, base, "{mutation_dir}/{case}: inverse() must restore the pre-mutation document");
    }
}

/// 🔤️ A `create-*` inserts at its collection's CANONICAL sorted position, so an undo puts the row
/// back exactly where it was and two authors who create the same id agree on the index.
#[test]
fn every_collection_stays_sorted_after_a_canonical_insert() {
    for (mutation_dir, case, base, mutation) in fixture_cases() {
        let (forward, _) = apply_mutation(&base, &mutation).expect("forward apply");
        let ids: Vec<String> = forward.slots.iter().map(|slot| slot.id.clone()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        assert_eq!(ids, sorted, "{mutation_dir}/{case}: slots left their canonical order");
        let ids: Vec<String> = forward.tiles.iter().map(|tile| tile.id.clone()).collect();
        let mut sorted = ids.clone();
        sorted.sort();
        assert_eq!(ids, sorted, "{mutation_dir}/{case}: tiles left their canonical order");
    }
}

/// ⚡️ Every kind round-trips through the single-line op text and the binary state-patch encodings.
#[test]
fn every_mutation_round_trips_through_text_and_binary_op_encodings() {
    for (mutation_dir, case, _base, mutation) in fixture_cases() {
        let targets: &dyn store::ArtifactOperationTargets = &mutation;
        let authored = protocol::Mutation::<Wfc3dSnapshot>::conflict_target(&mutation);
        assert_eq!(targets.len(), authored.len());
        for (index, text) in authored.iter().enumerate() {
            let mut bytes = vec![0; targets.segment_len(index).unwrap()];
            assert_eq!(targets.read_segment(index, 0, &mut bytes).unwrap(), text.len());
            assert_eq!(bytes, text.as_bytes());
        }
        let line = <Wfc3dMutation as protocol::OpText>::print_op(&mutation);
        assert!(!line.trim().is_empty(), "{mutation_dir}/{case}: op text must not be empty");
        assert_eq!(<Wfc3dMutation as protocol::OpText>::parse_op(&line).expect("op text parses"), mutation, "{mutation_dir}/{case}: op text round trip");
        let bytes = <Wfc3dMutation as protocol::OpBinary>::encode_op(&mutation).expect("op binary encodes");
        assert_eq!(<Wfc3dMutation as protocol::OpBinary>::decode_op(&bytes).expect("op binary decodes"), mutation, "{mutation_dir}/{case}: op binary round trip");
        dsl::original_receiving::check_receiving_round_trip(std::slice::from_ref(&mutation))
            .unwrap_or_else(|error| panic!("{mutation_dir}/{case}: original binary receiving: {error}"));
    }
}

/// 🎯️ A refused mutation raises its own diagnostic and produces an EMPTY delta, so applying it is a
/// no-op on the document rather than an error — the guard order (`target-missing` → invariant →
/// no-op → apply) has to hold on a real refusal, not only on paper.
#[test]
fn a_missing_target_is_refused_and_changes_nothing() {
    let base = fixture_base();
    let outcome = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::diff(&delete_slot("ghost".into()), &base);
    assert!(outcome.messages().iter().any(|message| message.code.0 == "mutation.target-missing"), "a missing slot must be named");
    assert_eq!(outcome.diff(), &Wfc3dDiff::default(), "a refusal authors no delta");
    let mut projection = base.clone();
    vcs::apply_mutation(&projection, &delete_slot("ghost".into())).map(|(applied_state, _)| { projection = applied_state; }).expect("an empty delta still applies");
    assert_eq!(projection, base, "a refused mutation must leave the document untouched");
}

/// 🚫️ A duplicate id is FATAL, never a silent overwrite.
#[test]
fn a_duplicate_id_is_fatal() {
    let base = fixture_base();
    let duplicate = create_tile(0, Tile { id: "room".into(), label: None, weight: 1.0, media: TileMedia3d::default() });
    let outcome = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::diff(&duplicate, &base);
    assert!(outcome.messages().iter().any(|message| message.code.0 == "mutation.duplicate-id"));
}
//#endregion 🔖️Laws

/// 🚧️ A restriction is canonicalised by its builder, an unknown tile or slot is refused and an unchanged list warns.
#[test]
fn restrict_slot_canonicalises_refuses_and_warns() {
    let base = fixture_base_restricted();
    assert_eq!(restrict_slot("room-a".into(), vec!["room".into(), "corridor".into(), "room".into()]), restrict_slot("room-a".into(), vec!["corridor".into(), "room".into()]));
    let code = |mutation: Wfc3dMutation| <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::diff(&mutation, &base).messages().first().map(|message| message.code.0.clone());
    assert_eq!(code(restrict_slot("ghost".into(), Vec::new())).as_deref(), Some("mutation.target-missing"));
    assert_eq!(code(restrict_slot("room-a".into(), vec!["ghost".into()])).as_deref(), Some("mutation.target-missing"));
    assert_eq!(code(restrict_slot("room-a".into(), vec!["room".into(), "corridor".into()])).as_deref(), Some("mutation.no-op"));
    assert_eq!(code(restrict_slot("room-b".into(), Vec::new())).as_deref(), Some("mutation.no-op"));
}

/// 🧫️ The committed vectors that have no leaf test of their own hold: diff, outcome codes and after-snapshot.
#[test]
fn committed_vectors_hold() {
    macro_rules! vector {
        ($directory:literal) => {
            (
                fixture_text!(concat!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/", $directory, "/📸️snapshot/⬅️before/🔣️.json")),
                fixture_text!(concat!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/", $directory, "/🦠️mutation/🔣️.json")),
                fixture_text!(concat!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/", $directory, "/🔺️diff/🔣️.json")),
                fixture_text!(concat!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/", $directory, "/📸️snapshot/➡️after/🔣️.json")),
            )
        };
    }
    for (before, mutation, diff, after) in [
        vector!("🚧️restrict-slot/🔓️lifts-the-restriction-on-room-a"),
        vector!("🚧️restrict-slot/⛔️refuses-an-unknown-tile"),
        vector!("🗑️delete-tile/🧹️narrows-the-restriction-on-room-a"),
        vector!("🧷️set-slot-pins/🧷️pins-the-whole-solution"),
        vector!("🧷️set-slot-pins/🔀️releases-a-pin-and-keeps-the-rest"),
        vector!("🧷️set-slot-pins/⛔️refuses-a-changed-layout"),
        vector!("🧱️set-slot-restrictions/🧱️restricts-both-rooms"),
        vector!("🧱️set-slot-restrictions/⛔️refuses-a-changed-layout"),
        vector!("🔁️replace-content/🔁️loads-another-document"),
        vector!("🔁️replace-content/⛔️refuses-a-repeated-tile"),
    ] {
        let decode = |text: &str| semio_framework_pack_json::from_json_str::<Wfc3dSnapshot>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("snapshot decodes");
        let base = decode(before);
        let mutation: Wfc3dMutation = semio_framework_pack_json::from_json_str(mutation, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("mutation decodes");
        let expected: Wfc3dDiff = semio_framework_pack_json::from_json_str(diff, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("diff decodes");
        let raised = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::diff(&mutation, &base);
        assert_eq!(raised.diff(), &expected);
        assert_eq!(apply_mutation(&base, &mutation).expect("applies").0, decode(after));
    }
}

//#region 🏭️EvidenceGenerator
/// 🏭️ Writes every case's committed quintet from the SAME table the laws above read. Ignored by
/// default: it authors files, it does not assert. Run with
/// `cargo test -p semio-s-artifact-wfc-3d --lib -- --ignored regenerate_committed_fixture_quintets`.
#[test]
#[ignore]
fn regenerate_committed_fixture_quintets() {
    let root = fixture_path!("../../../../🧪️tests/🧫️fixtures/🧬️mutations");
    for (mutation_dir, case, base, mutation) in fixture_cases() {
        let directory = root.join(mutation_dir).join(case);
        std::fs::create_dir_all(directory.join("📸️snapshot/⬅️before")).expect("before dir");
        std::fs::create_dir_all(directory.join("📸️snapshot/➡️after")).expect("after dir");
        std::fs::create_dir_all(directory.join("🦠️mutation")).expect("mutation dir");
        std::fs::create_dir_all(directory.join("🔺️diff")).expect("diff dir");
        std::fs::create_dir_all(directory.join("🎯️outcome")).expect("outcome dir");

        let raised = <Wfc3dMutation as ColdMutation<Wfc3dSnapshot>>::diff(&mutation, &base);
        let (after, _) = apply_mutation(&base, &mutation).expect("forward apply");
        let messages: Vec<String> = raised
            .messages()
            .iter()
            .map(|message| {
                let level = semio_framework_pack_json::to_json_string(&message.level);
                format!("{{\"level\":{level},\"code\":{}}}", semio_framework_pack_json::to_json_string(&message.code.0))
            })
            .collect();
        let outcome = if messages.is_empty() { "{\"status\":\"applied\"}".to_string() } else { format!("{{\"status\":\"applied\",\"messages\":[{}]}}", messages.join(",")) };

        std::fs::write(directory.join("📸️snapshot/⬅️before/🔣️.json"), semio_framework_pack_json::to_json_string(&base)).expect("write before");
        std::fs::write(directory.join("📸️snapshot/➡️after/🔣️.json"), semio_framework_pack_json::to_json_string(&after)).expect("write after");
        std::fs::write(directory.join("🦠️mutation/🔣️.json"), semio_framework_pack_json::to_json_string(&mutation)).expect("write mutation");
        std::fs::write(directory.join("🔺️diff/🔣️.json"), semio_framework_pack_json::to_json_string(raised.diff())).expect("write diff");
        std::fs::write(directory.join("🎯️outcome/🔣️.json"), outcome).expect("write outcome");
    }
}
//#endregion 🏭️EvidenceGenerator

#[test]
fn solver_operation_round_trips_text_and_binary() {
    use protocol::{OpBinary, OpText};
    for solver in [crate::schema::snapshot::Wfc3dSolver::default(), crate::schema::snapshot::Wfc3dSolver::from_parts("mrv", Some(1000), "luby", Some(8), None, 3).unwrap()] {
        let operation = change_solver(solver);
        let text = operation.print_op();
        assert_eq!(Wfc3dMutation::parse_op(&text).unwrap(), operation);
        assert_eq!(Wfc3dMutation::decode_op(&operation.encode_op().unwrap()).unwrap(), operation);
    }
    assert!(Wfc3dMutation::parse_op("change-solver heuristic=\"mrv\" restart-kind=\"fixed\" max-attempts=1").is_err());
}
