//! 🧪️ The multi-slot commands answer the committed batch vector an independent TypeScript model also answers.

use super::*;
use crate::schema::snapshot::{Slot3d, Tile};

#[test]
fn the_language_agnostic_batch_vector_holds() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧺️batch.json")).expect("the vector parses");
    let strings = |value: &serde_json::Value| -> Vec<String> { value.as_array().expect("a list").iter().map(|item| item.as_str().expect("a string").to_owned()).collect() };
    let document = Wfc3dSnapshot {
        tiles: strings(&law["tiles"]).into_iter().map(|id| Tile { id, weight: 1.0, ..Default::default() }).collect(),
        slots: law["slots"].as_array().expect("slots").iter().map(|slot| Slot3d { id: slot["id"].as_str().expect("id").into(), width: 1.0, height: 1.0, depth: 1.0, pinned_tile_id: slot["pin"].as_str().map(Into::into), restricted_tile_ids: strings(&slot["restriction"]), ..Default::default() }).collect(),
        ..Default::default()
    };
    let tiles_by_slot = |value: &serde_json::Value| -> BTreeMap<String, String> { value.as_object().expect("shown").iter().map(|(slot, tile)| (slot.clone(), tile.as_str().expect("tile").to_owned())).collect() };
    for case in law["cases"].as_array().expect("cases") {
        let shown = tiles_by_slot(case.get("shown").unwrap_or(&law["shown"]));
        let (ids, tiles) = (strings(&case["slots"]), strings(&case["tiles"]));
        let command = match case["command"].as_str().expect("command") {
            "pin" => Wfc3dEditorCommand::PinSlots { ids, tile_id: tiles[0].clone() },
            "restrict" => Wfc3dEditorCommand::RestrictSlots { ids, tile_ids: tiles },
            "release" => Wfc3dEditorCommand::ReleaseSlots { ids },
            "keep" => Wfc3dEditorCommand::KeepPreview { ids },
            other => panic!("unknown command {other}"),
        };
        let scope = Wfc3dCommandScope { shown, ..Default::default() };
        let answer = batch_emit(&command, &document, &Wfc3dConfig::default(), &scope);
        if let Some(refused) = case["refused"].as_u64() {
            let Err(fault) = answer else { panic!("an excluded tile is not pinned: {case}") };
            assert_eq!((fault.code.0.as_str(), fault.params.as_ref().and_then(|params| params.get("count"))), ("wfc3d.slot.tile-excluded", Some(refused.to_string().as_str())), "{case}");
            continue;
        }
        let emit = answer.expect("the command dispatches").expect("a batch command");
        assert_eq!(emit.artifact_mutations.len() as u64, case["mutations"].as_u64().expect("count"), "{case}");
        let after = emit.artifact_mutations.iter().fold(document.clone(), |current, mutation| vcs::apply_mutation(&current, mutation).expect("applies").0);
        let actual: Vec<serde_json::Value> = after.slots.iter().map(|slot| serde_json::json!([slot.pinned_tile_id, slot.restricted_tile_ids])).collect();
        assert_eq!(serde_json::Value::Array(actual), case["expected"], "{case}");
    }
}

/// ▶️ A solve starts the fill run on the dispatching window and is refused without one.
#[test]
fn a_solve_names_the_dispatching_window() {
    let solve = |scope: &Wfc3dCommandScope| batch_emit(&Wfc3dEditorCommand::Solve, &Wfc3dSnapshot::default(), &Wfc3dConfig::default(), scope);
    let emit = solve(&Wfc3dCommandScope { window_id: Some("preview-1".into()), ..Default::default() }).expect("the solve dispatches").expect("a run command");
    let window = emit.effects.iter().find_map(|effect| match effect {
        Effect::DispatchAction { args: Some(args), .. } => args.get(semio_framework_tool_run::TOOL_RUN_ARG_WINDOW_ID).and_then(semio_framework_value::DslValue::as_str),
        _ => None,
    });
    assert_eq!(window, Some("preview-1"));
    assert!(solve(&Wfc3dCommandScope::default()).is_err(), "a run needs a window");
}

/// 🪜️ The largest document is planned in bounded steps and leaves one undo step of one packed operation per field.
#[test]
fn restricting_every_pinned_slot_of_the_largest_document_takes_bounded_steps_and_one_packed_operation() {
    let mut document = crate::examples::two_room_corridor::snapshot();
    let slot = document.slots[0].clone();
    let tile = document.tiles[0].id.clone();
    let other = document.tiles[1].id.clone();
    document.slots = (0..65536).map(|index| Slot3d { id: format!("slot-{index:05}"), pinned_tile_id: Some(other.clone()), restricted_tile_ids: Vec::new(), ..slot.clone() }).collect();
    let command = Wfc3dEditorCommand::RestrictSlots { ids: document.slots.iter().map(|slot| slot.id.clone()).collect(), tile_ids: vec![tile.clone()] };
    let mut edit = Wfc3dSlotEdit::begin(&command, &document, &Wfc3dConfig::default(), &Wfc3dCommandScope::default()).expect("accepted").expect("a slot edit");
    let mut steps = 0;
    loop {
        let before = edit.read();
        let done = edit.step(&document, WFC_3D_SLOT_EDIT_STEP);
        assert!(edit.read() - before <= WFC_3D_SLOT_EDIT_STEP);
        steps += 1;
        if done {
            break;
        }
    }
    assert_eq!(steps, 2 * 65536 / WFC_3D_SLOT_EDIT_STEP);
    let emit = edit.finish(&document).expect("emits");
    assert_eq!(emit.artifact_mutations.len(), 1);
    let mut current = document.clone();
    let mut undo = Vec::new();
    for mutation in &emit.artifact_mutations {
        let inverse = <Wfc3dMutation as protocol::ColdMutation<Wfc3dSnapshot>>::inverse(mutation, &current).expect("inverse");
        assert_eq!(inverse.len(), 2);
        undo.extend(inverse);
        let outcome = <Wfc3dMutation as protocol::ColdMutation<Wfc3dSnapshot>>::diff(mutation, &current).into_parts().0;
        assert_eq!(outcome.slots.modified.len(), 65536);
        current = vcs::apply_mutation(&current, mutation).expect("applies").0;
    }
    assert!(current.slots.iter().all(|slot| slot.pinned_tile_id.is_none() && slot.restricted_tile_ids == [tile.clone()]));
    let restored = undo.iter().rev().fold(current, |current, mutation| vcs::apply_mutation(&current, mutation).expect("undoes").0);
    assert_eq!(restored, document);
}

/// 📌️ Pinning every slot is accepted at any size the schema allows and leaves one packed operation below the sync limit: by id
/// while the names fit, by position beyond that, undone and redone exactly.
#[test]
fn pinning_every_slot_takes_bounded_steps_and_one_packed_operation_up_to_the_largest_document() {
    use crate::schema::mutations::set_slot_pins::WFC_3D_ID_FORM_BYTES;
    use protocol::OpBinary;
    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../🧬️schema/🧬️mutations/🧷️set-slot-pins/🧪️tests/🧫️fixtures/📏️packed-slots.json")).expect("the packed slot law parses");
    let limit = law["largestOperationBytes"].as_u64().expect("the operation limit") as usize;
    let mut base = crate::examples::two_room_corridor::snapshot();
    let slot = base.slots[0].clone();
    let tile = base.tiles[0].id.clone();
    let named = (WFC_3D_ID_FORM_BYTES - (tile.len() + 7)) / ("slot-00000".len() + 7);
    for (count, by_id) in [(named, true), (named + 1, false), (65536, false)] {
        let mut document = base.clone();
        document.slots = (0..count).map(|index| Slot3d { id: format!("slot-{index:05}"), pinned_tile_id: None, restricted_tile_ids: Vec::new(), ..slot.clone() }).collect();
        let command = Wfc3dEditorCommand::PinSlots { ids: document.slots.iter().map(|slot| slot.id.clone()).collect(), tile_id: tile.clone() };
        let mut edit = Wfc3dSlotEdit::begin(&command, &document, &Wfc3dConfig::default(), &Wfc3dCommandScope::default()).expect("accepted").expect("a slot edit");
        loop {
            let before = edit.read();
            let done = edit.step(&document, WFC_3D_SLOT_EDIT_STEP);
            assert!(edit.read() - before <= WFC_3D_SLOT_EDIT_STEP);
            if done {
                break;
            }
        }
        let emit = edit.finish(&document).expect("emits");
        let [operation] = emit.artifact_mutations.as_slice() else { panic!("{count} slots are one operation") };
        let Wfc3dMutation::SetSlotPins(payload) = operation else { panic!("a pin operation") };
        assert_eq!((payload.layout.is_empty(), payload.slots.len()), (by_id, if by_id { count } else { 0 }), "{count}");
        assert!(operation.encode_op().expect("encodes").len() <= limit, "{count}");
        let inverse = <Wfc3dMutation as protocol::ColdMutation<Wfc3dSnapshot>>::inverse(operation, &document).expect("inverse");
        let pinned = vcs::apply_mutation(&document, operation).expect("applies").0;
        assert!(pinned.slots.iter().all(|slot| slot.pinned_tile_id.as_ref() == Some(&tile)), "{count}");
        let undone = inverse.iter().rev().fold(pinned.clone(), |current, step| vcs::apply_mutation(&current, step).expect("undoes").0);
        assert_eq!(undone, document, "{count}");
        assert_eq!(vcs::apply_mutation(&undone, operation).expect("redoes").0, pinned, "{count}");
    }
}

#[test]
fn the_language_agnostic_slot_edit_law_holds() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🪜️slot-edit.json")).expect("the law parses");
    assert_eq!(law["budget"].as_u64(), Some(WFC_3D_SLOT_EDIT_STEP as u64));
    assert_eq!(law["leaves"].as_u64(), Some(crate::schema::mutations::set_slot_restrictions::WFC_3D_SLOT_EDIT_LEAVES as u64));
    for case in law["cases"].as_array().expect("cases") {
        let mut document = crate::examples::two_room_corridor::snapshot();
        let slot = document.slots[0].clone();
        let other = document.tiles[1].id.clone();
        let pinned = (case["changesPerSlot"].as_u64() == Some(2)).then_some(other);
        let restricted = if pinned.is_some() { vec![document.tiles[1].id.clone()] } else { Vec::new() };
        document.slots = (0..case["slots"].as_u64().expect("slots")).map(|index| Slot3d { id: format!("slot-{index:05}"), pinned_tile_id: pinned.clone(), restricted_tile_ids: restricted.clone(), ..slot.clone() }).collect();
        let ids = document.slots.iter().map(|slot| slot.id.clone()).collect();
        let tile = document.tiles[0].id.clone();
        let command = if pinned.is_some() { Wfc3dEditorCommand::ReleaseSlots { ids } } else { Wfc3dEditorCommand::PinSlots { ids, tile_id: tile } };
        let mut edit = Wfc3dSlotEdit::begin(&command, &document, &Wfc3dConfig::default(), &Wfc3dCommandScope::default()).expect("accepted").expect("a slot edit");
        let mut steps = 1;
        while !edit.step(&document, WFC_3D_SLOT_EDIT_STEP) {
            steps += 1;
        }
        assert_eq!(Some(steps), case["steps"].as_u64(), "{case}");
        assert_eq!(Some(edit.finish(&document).expect("emits").artifact_mutations.len() as u64), case["mutations"].as_u64(), "{case}");
    }
}

/// 🕳️ A command that names a slot the document does not have changes nothing and says how many are missing.
#[test]
fn a_command_naming_an_unknown_slot_is_refused_whole() {
    let document = crate::examples::two_room_corridor::snapshot();
    let ids = vec!["room-a".to_owned(), "nowhere".to_owned()];
    let Err(fault) = batch_emit(&Wfc3dEditorCommand::PinSlots { ids, tile_id: "room".into() }, &document, &Wfc3dConfig::default(), &Wfc3dCommandScope::default()) else { panic!("an unknown slot is not skipped by a command") };
    assert_eq!((fault.code.0.as_str(), fault.params.as_ref().and_then(|params| params.get("count"))), ("wfc3d.slot.unknown", Some("1")));
}
