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
    let shown: BTreeMap<String, String> = law["shown"].as_object().expect("shown").iter().map(|(slot, tile)| (slot.clone(), tile.as_str().expect("tile").to_owned())).collect();
    for case in law["cases"].as_array().expect("cases") {
        let (ids, tiles) = (strings(&case["slots"]), strings(&case["tiles"]));
        let command = match case["command"].as_str().expect("command") {
            "pin" => Wfc3dEditorCommand::PinSlots { ids, tile_id: tiles[0].clone() },
            "restrict" => Wfc3dEditorCommand::RestrictSlots { ids, tile_ids: tiles },
            "release" => Wfc3dEditorCommand::ReleaseSlots { ids },
            "keep" => Wfc3dEditorCommand::KeepPreview { ids },
            other => panic!("unknown command {other}"),
        };
        let scope = Wfc3dCommandScope { shown: shown.clone(), ..Default::default() };
        let emit = batch_emit(&command, &document, &Wfc3dConfig::default(), &scope).expect("the command dispatches").expect("a batch command");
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
fn pinning_every_slot_of_the_largest_document_takes_bounded_steps_and_one_packed_operation() {
    let mut document = crate::examples::two_room_corridor::snapshot();
    let slot = document.slots[0].clone();
    let tile = document.tiles[0].id.clone();
    let other = document.tiles[1].id.clone();
    document.slots = (0..65536).map(|index| Slot3d { id: format!("slot-{index:05}"), pinned_tile_id: None, restricted_tile_ids: vec![other.clone()], ..slot.clone() }).collect();
    let command = Wfc3dEditorCommand::PinSlots { ids: document.slots.iter().map(|slot| slot.id.clone()).collect(), tile_id: tile.clone() };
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
    assert_eq!(emit.artifact_mutations.len(), 2);
    let mut current = document.clone();
    let mut undo = Vec::new();
    for mutation in &emit.artifact_mutations {
        let inverse = <Wfc3dMutation as protocol::ColdMutation<Wfc3dSnapshot>>::inverse(mutation, &current).expect("inverse");
        assert_eq!(inverse.len(), 1);
        undo.extend(inverse);
        let outcome = <Wfc3dMutation as protocol::ColdMutation<Wfc3dSnapshot>>::diff(mutation, &current).into_parts().0;
        assert_eq!(outcome.slots.modified.len(), 65536);
        current = vcs::apply_mutation(&current, mutation).expect("applies").0;
    }
    assert!(current.slots.iter().all(|slot| slot.pinned_tile_id.as_ref() == Some(&tile) && slot.restricted_tile_ids.is_empty()));
    let restored = undo.iter().rev().fold(current, |current, mutation| vcs::apply_mutation(&current, mutation).expect("undoes").0);
    assert_eq!(restored, document);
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
        let restricted = if case["changesPerSlot"].as_u64() == Some(2) { vec![other] } else { Vec::new() };
        document.slots = (0..case["slots"].as_u64().expect("slots")).map(|index| Slot3d { id: format!("slot-{index:05}"), pinned_tile_id: None, restricted_tile_ids: restricted.clone(), ..slot.clone() }).collect();
        let command = Wfc3dEditorCommand::PinSlots { ids: document.slots.iter().map(|slot| slot.id.clone()).collect(), tile_id: document.tiles[0].id.clone() };
        let mut edit = Wfc3dSlotEdit::begin(&command, &document, &Wfc3dConfig::default(), &Wfc3dCommandScope::default()).expect("accepted").expect("a slot edit");
        let mut steps = 1;
        while !edit.step(&document, WFC_3D_SLOT_EDIT_STEP) {
            steps += 1;
        }
        assert_eq!(Some(steps), case["steps"].as_u64(), "{case}");
        assert_eq!(Some(edit.finish(&document).expect("emits").artifact_mutations.len() as u64), case["mutations"].as_u64(), "{case}");
    }
}
