//! 🧪️ Editor surface laws: the manifest is canonical, every command dispatches to the mutation it
//! names, camera and armed-tile verbs never touch the document, and both windows render.

use crate::{editor::wfc3d::config::Wfc3dConfig, editor::wfc3d::config::Wfc3dConfigMutation};
use crate::editor::wfc3d::modes::edit;
use crate::{editor::wfc3d::modes::edit::windows::graph, editor::wfc3d::modes::edit::windows::preview};
use crate::editor::wfc3d::transient::Wfc3dTransient;
use crate::{mutations::delete_slot, mutations::disconnect_slots, mutations::move_slot, mutations::pin_slot, mutations::resize_slot};
use crate::{Wfc3dMutation, Wfc3dSnapshot, WFC3D_DIALECT, WFC3D_DOCUMENT_SCHEMA};
use semio_plugin::Emit;
use semio_plugin::Fault;
use crate::editor::wfc3d::*;
use crate::mutations::drag_slots;
use semio_plugin::ArtifactEditor;
use semio_framework_test_fixtures::fixture_text;

fn document() -> Wfc3dSnapshot {
    crate::examples::two_room_corridor::snapshot()
}

/// ✏️ `ArtifactView`/`ConfigView` carry private fields, so nothing outside the framework can build
/// one — the editor's own pure `command_emit`/`render_body` split is what makes the mapping and the
/// per-window render reachable from here, and `handle`/`render` are one-line adapters over them.
fn dispatch(command: &Wfc3dEditorCommand, snapshot: &Wfc3dSnapshot, config: &Wfc3dConfig) -> Result<Emit<Wfc3dMutation, Wfc3dConfigMutation>, Fault> {
    command_emit(command, snapshot, config, "")
}

#[test]
fn the_editor_app_id_is_the_canonical_surface_id() {
    let definition = create_wfc3d_editor();
    assert_eq!(definition.id, "s.wfc.wfc3d@1/*#editor");
    assert_eq!(definition.breadcrumb, vec!["semio".to_string(), "wfc".to_string(), "3d".to_string()]);
}

/// 🪟️ Two windows, one layout: the problem on the left, its solution on the right.
#[test]
fn the_editor_declares_the_graph_and_the_preview_window() {
    let definition = create_wfc3d_editor();
    let ids: Vec<&str> = definition.window_kinds.iter().map(|window| window.id.as_str()).collect();
    assert_eq!(ids, vec![graph::WFC_GRAPH_WINDOW, preview::WFC_3D_PREVIEW_WINDOW]);
}

#[test]
fn the_editor_boots_on_a_real_document() {
    assert_eq!(<Wfc3dEditor as ArtifactEditor>::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births"), document());
    assert_eq!(<Wfc3dEditor as ArtifactEditor>::DIALECT, WFC3D_DIALECT);
}

/// ✏️ One command, one mutation — every user-facing verb reaches the schema tree's own builder.
#[test]
fn every_document_command_dispatches_to_exactly_one_mutation() {
    let document = document();
    let config = Wfc3dConfig::default();
    let commands = vec![
        Wfc3dEditorCommand::ChangeSeed { seed: 11 },
        Wfc3dEditorCommand::ChangeSolver { heuristic: "mrv".into(), max_backtracks: Some(500), restart: "geometric".into(), restart_base: Some(4), restart_factor: Some(1.5), max_attempts: 3 },
        Wfc3dEditorCommand::CreateSlot { id: "room-c".into(), x: 3.0, y: 0.0, z: 0.0, width: 1.0, height: 1.0, depth: 1.0 },
        Wfc3dEditorCommand::DeleteSlot { id: "room-b".into() },
        Wfc3dEditorCommand::MoveSlot { id: "room-b".into(), x: 2.0, y: 1.0, z: Some(0.0) },
        Wfc3dEditorCommand::ResizeSlot { id: "room-a".into(), width: 2.0, height: 1.0, depth: Some(1.0) },
        Wfc3dEditorCommand::ConnectSlots { id: "edge-a-b".into(), from_slot_id: "room-a".into(), to_slot_id: "room-b".into(), relation: String::new() },
        Wfc3dEditorCommand::DisconnectSlots { id: "edge-corridor-b".into() },
        Wfc3dEditorCommand::PinSlot { id: "room-a".into(), tile_id: String::new() },
        Wfc3dEditorCommand::UnpinSlot { id: "room-a".into() },
        Wfc3dEditorCommand::CreateTile { id: "stair".into(), label: None, weight: 0.0 },
        Wfc3dEditorCommand::DeleteTile { id: "corridor".into() },
        Wfc3dEditorCommand::ChangeTileWeight { tile_id: "room".into(), weight: 4.0 },
        Wfc3dEditorCommand::ChangeTileLabel { tile_id: "room".into(), label: Some("Chamber".into()) },
        Wfc3dEditorCommand::ChangeTileMedia { tile_id: "room".into(), shape: "pyramid".into(), width: 0.5, height: 0.5, depth: 1.0, color: "#336699".into() },
        Wfc3dEditorCommand::ChangeRule { id: "rule-room-room".into(), relation: None, allowed: false },
        Wfc3dEditorCommand::ChangeEdge { id: "edge-corridor-b".into(), from_slot_id: "room-a".into(), to_slot_id: "room-b".into(), relation: "adjacent".into() },
        Wfc3dEditorCommand::CreateRule { id: "rule-x".into(), tile_a_id: "room".into(), tile_b_id: "corridor".into(), relation: None, allowed: false },
        Wfc3dEditorCommand::DeleteRule { id: "rule-room-room".into() },
        Wfc3dEditorCommand::RestrictSlots { ids: vec!["room-b".into()], tile_ids: vec!["room".into()] },
    ];
    let without_command = ["drag-slots", "set-slot-positions", "set-slot-pins", "set-slot-restrictions", "replace-content"];
    assert!(without_command.iter().all(|kind| crate::mutations::KINDS.contains(kind)), "the kinds without a command of their own are document mutation kinds");
    assert_eq!(commands.len(), crate::mutations::KINDS.len() - without_command.len(), "every document mutation kind but the drag gestures, the two bulk slot forms and the example replacement has a command of its own");
    for command in commands {
        let emit = match dispatch(&command, &document, &config) {
            Ok(emit) => emit,
            Err(fault) => panic!("{command:?} must dispatch: {fault:?}"),
        };
        assert_eq!(emit.artifact_mutations.len(), 1, "{command:?} must emit exactly one mutation");
        assert!(emit.config_mutations.is_empty(), "{command:?} must not touch the pane config");
    }
}

/// 🎥️ The two view verbs go to the PER-PANE config and never to the document, so a camera move can
/// never enter the undo history.
#[test]
fn the_view_verbs_touch_the_config_and_never_the_document() {
    let document = document();
    let config = Wfc3dConfig::default();
    for command in [Wfc3dEditorCommand::ChangeCamera { x: 1.0, y: 2.0, zoom: 3.0 }, Wfc3dEditorCommand::ChangeOrbit { target_x: 1.0, target_y: 2.0, target_z: 3.0, yaw: 0.5, pitch: 0.4, distance: 9.0 }, Wfc3dEditorCommand::ChangeActiveTile { tile_id: "room".into() }] {
        let emit = match dispatch(&command, &document, &config) {
            Ok(emit) => emit,
            Err(fault) => panic!("{command:?} must dispatch: {fault:?}"),
        };
        assert!(emit.artifact_mutations.is_empty(), "{command:?} must author no document mutation");
        assert_eq!(emit.config_mutations.len(), 1);
    }
}

/// 🀄️ A pin with no explicit tile uses the PANE's armed tile; with none armed it falls back to the
/// document's first tile rather than emitting an id the mutation would refuse.
#[test]
fn a_pin_with_no_explicit_tile_uses_the_panes_armed_tile() {
    let document = document();
    let armed = Wfc3dConfig { active_tile_id: "room".into(), ..Default::default() };
    let emit = dispatch(&Wfc3dEditorCommand::PinSlot { id: "room-a".into(), tile_id: String::new() }, &document, &armed).unwrap_or_else(|_| panic!("pin dispatches"));
    assert_eq!(emit.artifact_mutations, vec![pin_slot("room-a".into(), "room".into())]);
    let emit = dispatch(&Wfc3dEditorCommand::PinSlot { id: "room-a".into(), tile_id: String::new() }, &document, &Wfc3dConfig::default()).unwrap_or_else(|_| panic!("pin dispatches"));
    assert_eq!(emit.artifact_mutations, vec![pin_slot("room-a".into(), "corridor".into())], "the fallback is the document's FIRST tile");
}

#[test]
fn a_pin_into_an_empty_catalogue_is_a_clear_domain_fault_not_a_refused_mutation() {
    let mut document = document();
    document.tiles.clear();
    document.rules.clear();
    let fault = match dispatch(&Wfc3dEditorCommand::PinSlot { id: "room-a".into(), tile_id: String::new() }, &document, &Wfc3dConfig::default()) {
        Ok(_) => panic!("a pin into an empty catalogue must fault"),
        Err(fault) => fault,
    };
    assert!(format!("{fault:?}").contains("wfc3d.tile.unknown-pin"));
}

/// 📐️ A zero extent from a form default is substituted with the unit value, so the editor never
/// emits a command its own invariant guard would refuse.
#[test]
fn a_zero_extent_command_is_normalised_to_a_unit_box() {
    let document = document();
    let emit = dispatch(&Wfc3dEditorCommand::CreateSlot { id: "room-c".into(), x: 0.0, y: 0.0, z: 0.0, width: 0.0, height: 0.0, depth: 0.0 }, &document, &Wfc3dConfig::default()).unwrap_or_else(|_| panic!("dispatch"));
    let (applied, _) = vcs::apply_mutation(&document, &emit.artifact_mutations[0]).expect("the normalised slot applies");
    let slot = applied.slots.iter().find(|slot| slot.id == "room-c").expect("room-c exists");
    assert_eq!((slot.width, slot.height, slot.depth), (1.0, 1.0, 1.0));
}

/// 🔤️ A created row lands at its collection's canonical sorted position, so an undo restores it there.
#[test]
fn a_created_row_lands_at_its_canonical_sorted_position() {
    let document = document();
    let emit = dispatch(&Wfc3dEditorCommand::CreateTile { id: "attic".into(), label: None, weight: 1.0 }, &document, &Wfc3dConfig::default()).unwrap_or_else(|_| panic!("dispatch"));
    let (applied, _) = vcs::apply_mutation(&document, &emit.artifact_mutations[0]).expect("apply");
    assert_eq!(applied.tiles.first().map(|tile| tile.id.as_str()), Some("attic"), "\"attic\" sorts before \"corridor\"");
}

#[test]
fn both_window_bodies_render_for_every_example() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let config = Wfc3dConfig::default();
    let transient = crate::editor::wfc3d::transient::Wfc3dTransient::default();
    for document in [crate::examples::two_room_corridor::snapshot(), crate::examples::wall_roof_facade_strip::snapshot(), crate::examples::tower_stack::snapshot()] {
        for body in [graph::WFC_GRAPH_BODY, preview::WFC_3D_PREVIEW_BODY] {
            let tree = render_body(body, &document, &config, &transient, None, None, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).unwrap_or_else(|error| panic!("{body} must render: {error:?}"));
            assert!(!format!("{tree:?}").is_empty());
        }
    }
}

#[test]
fn an_unknown_body_key_renders_a_label_instead_of_failing() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    assert!(render_body("nope", &document(), &Wfc3dConfig::default(), &crate::editor::wfc3d::transient::Wfc3dTransient::default(), None, None, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).is_ok());
}

/// 🕸️ The graph view is a plan that draws height upwards, so that stacked slots do not hide each other. It also SCALES into canvas units, because a slot is a box
/// in metres and a one-metre node at viewport zoom 1 is one pixel.
#[test]
fn the_graph_view_projects_the_plan_scaled_and_draws_height_upwards() {
    use crate::editor::wfc3d::modes::edit::windows::graph::SlotGraphView;
    let document = crate::examples::tower_stack::snapshot();
    let slots = Wfc3dGraphView(&document).graph_slots();
    assert_eq!(slots.len(), document.slots.len());
    let cantilever = slots.iter().find(|slot| slot.id == "cantilever").expect("the cantilever projects");
    assert_eq!((cantilever.x, cantilever.y), (2.0 * WFC_3D_GRAPH_UNIT, -3.0 * WFC_3D_GRAPH_UNIT), "height points up the canvas");
}

/// ✋️ A released node drag — the node-graph gesture record — is ONE relative `drag-slots` in DOCUMENT units with
/// `dz = 0`: the canvas never saw the third axis, so a drag cannot flatten a stack. An absolute `move` row is no
/// gesture record and is refused by name.
#[test]
fn a_dragged_node_lands_one_drag_slots_in_document_units_keeping_z() {
    let document = crate::examples::tower_stack::snapshot();
    let authored = document.slots.iter().find(|slot| slot.id == "cantilever").expect("the cantilever exists").clone();
    let operations = format!(r#"[{{"operation":"move","gestureId":"node-drag:1","nodeIds":["cantilever"],"dx":{},"dy":{}}}]"#, 2.5 * WFC_3D_GRAPH_UNIT, 2.0 * WFC_3D_GRAPH_UNIT);
    let mutations = graph_edit_mutations(&document, &operations).expect("the gesture lowers");
    assert_eq!(mutations.len(), 1, "one gesture is one edit, never one per pointer tick");
    assert_eq!(mutations, vec![drag_slots(vec!["cantilever".into()], 2.5, 2.0, 0.0)]);
    let mut moved = document.clone();
    vcs::apply_mutation(&moved, &mutations[0]).map(|(applied_state, _)| { moved = applied_state; }).expect("the drag applies");
    let landed = moved.slots.iter().find(|slot| slot.id == "cantilever").expect("the cantilever survives its drag");
    assert_eq!((landed.x, landed.y, landed.z), (authored.x + 2.5, authored.y + 2.0, authored.z), "z is kept");
    let absolute = format!(r#"[{{"operation":"move","nodeId":"cantilever","x":{},"y":{}}}]"#, 4.0 * WFC_3D_GRAPH_UNIT, 5.0 * WFC_3D_GRAPH_UNIT);
    let Err(fault) = graph_edit_mutations(&document, &absolute) else { panic!("an absolute move row is no gesture record") };
    assert_eq!(fault.code.0, "wfc3d.node-graph.row");
}

/// 🧾️ With command authority (an admission's seed) a release is ONE `ToolTransaction` of `<appId>#nodeGraphEdit`;
/// two releases are two transactions; one that moves nothing leaves zero trace.
#[test]
fn a_seeded_release_is_one_tool_transaction_and_nothing_moved_is_zero_trace() {
    let document = crate::examples::two_room_corridor::snapshot();
    let record = |gesture: &str, dx: f64| Wfc3dEditorCommand::NodeGraphEdit { operations_json: format!(r#"[{{"operation":"move","gestureId":"{gesture}","nodeIds":["room-a"],"dx":{},"dy":0.0}}]"#, dx * WFC_3D_GRAPH_UNIT) };
    let first = command_emit(&record("node-drag:1", 1.0), &document, &Wfc3dConfig::default(), "seed-one").expect("the drag dispatches");
    let transaction = first.transaction.clone().expect("the release is a tool transaction");
    assert!(transaction.id.starts_with("tx-") && transaction.tool == "s.wfc.wfc3d@1/*#editor#nodeGraphEdit", "{transaction:?}");
    let second = command_emit(&record("node-drag:2", 1.0), &document, &Wfc3dConfig::default(), "seed-two").expect("the second drag dispatches");
    assert_ne!(second.transaction.expect("second ref").id, transaction.id, "two releases are two transactions");
    let idle = command_emit(&record("node-drag:3", 0.0), &document, &Wfc3dConfig::default(), "seed-three").expect("an idle release dispatches");
    assert!(idle.artifact_mutations.is_empty() && idle.transaction.is_none(), "a release that moved nothing leaves zero trace");
}

/// 🔗 A connect gesture between two slot nodes mints ONE deterministic edge; repeating it is a
/// no-op, because a duplicate edge id is a fatal mutation invariant, not a second edge.
#[test]
fn a_connect_gesture_lands_one_connect_slots_and_never_duplicates() {
    let document = crate::examples::two_room_corridor::snapshot();
    let operations = r#"[{"operation":"connect","sourceNodeId":"room-a","sourcePortId":"room-a@adjacent-out","targetNodeId":"room-b","targetPortId":"room-b@adjacent-in"}]"#;
    let mutations = graph_edit_mutations(&document, operations).expect("the gesture lowers");
    assert!(matches!(mutations.as_slice(), [Wfc3dMutation::ConnectSlots(wire)] if wire.edge.from_slot_id == "room-a" && wire.edge.to_slot_id == "room-b"), "{mutations:?}");
    let repeated = r#"[{"operation":"connect","sourceNodeId":"room-a","sourcePortId":"adjacent-out","targetNodeId":"corridor","targetPortId":"adjacent-in"}]"#;
    assert!(graph_edit_mutations(&document, repeated).expect("the gesture lowers").is_empty(), "room-a already borders the corridor, so the gesture authors nothing");
}

/// 🎨️ Every bundled example resolves by its registered id, the empty id is the shell's own "default
/// document", and an unregistered id faults instead of opening a blank document.
#[test]
fn set_active_example_resolves_every_registered_example_and_refuses_the_rest() {
    for id in WFC_3D_EXAMPLE_IDS {
        assert_eq!(example_snapshot(id).expect("a registered example loads").schema, WFC3D_DOCUMENT_SCHEMA);
    }
    assert_eq!(example_snapshot("").expect("the empty id is the boot document"), crate::examples::two_room_corridor::snapshot());
    assert!(example_snapshot("nope").is_err(), "an unregistered example id must fault, not load a blank document");
}

/// 🧾️ The complete argument object one declared action is dispatched with, as its form would stage it.
fn bridge_args(action: &str) -> Option<semio_framework_value::DslValue> {
    let json = match action {
        "setActiveExample" => r#"{"exampleId":"tower-stack"}"#,
        "nodeGraphEdit" => r#"{"operations":[]}"#,
        "nodeGraphViewport" => r#"{"viewport":{"x":1,"y":2,"zoom":1}}"#,
        "change-seed" => r#"{"seed":3}"#,
        "change-solver" => r#"{"heuristic":"mrv","maxBacktracks":100,"restart":"luby","restartBase":4,"maxAttempts":2}"#,
        "create-slot" => r#"{"id":"s","x":0,"y":0,"z":2,"width":1,"height":1,"depth":3}"#,
        "delete-slot" | "unpin-slot" | "delete-tile" | "delete-rule" | "disconnect-slots" => r#"{"id":"x"}"#,
        "move-slot" => r#"{"id":"s","x":1,"y":2}"#,
        "resize-slot" => r#"{"id":"s","width":1,"height":2}"#,
        "connect-slots" => r#"{"id":"e","fromSlotId":"a","toSlotId":"b"}"#,
        "pin-slot" => r#"{"id":"s"}"#,
        "create-tile" => r#"{"id":"t","weight":1}"#,
        "change-tile-weight" => r#"{"tileId":"t","weight":2}"#,
        "change-tile-label" => r#"{"tileId":"t"}"#,
        "change-tile-media" => r#"{"tileId":"t","shape":"box","width":1,"height":1,"depth":1}"#,
        "create-rule" | "change-rule" => r#"{"id":"r","tileAId":"a","tileBId":"b","allowed":true}"#,
        "change-edge" => r#"{"id":"e","fromSlotId":"a","toSlotId":"b","relation":"adjacent"}"#,
        "change-camera" => r#"{"x":0,"y":0,"zoom":1}"#,
        "change-orbit" => r#"{"targetX":0,"targetY":0,"targetZ":0,"yaw":0,"pitch":0.4,"distance":5}"#,
        "change-active-tile" => r#"{"tileId":"t"}"#,
        "setCamera" => r#"{"windowId":"preview-1","camera":{"position":[0,-5,0],"target":[0,0,0],"zoom":1}}"#,
        "change-view" => r#"{"viewMode":"ghost","neighbourDepth":2}"#,
        "importMediaFile" => r#"{"name":"problem.txt","payload":"wfc3d"}"#,
        "commit-fill" => r#"{"payloadJson":"{}"}"#,
        _ => return None,
    };
    Some(semio_framework_pack_json::from_json_str(json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the staged args are JSON"))
}

/// 🔽️ The form of an action whose arguments are all choices, each staged with its first option as declared.
fn chosen_args(definition: &semio_plugin::AppDefinition, action: &str) -> Option<semio_framework_value::DslValue> {
    let windows = definition.window_kinds.iter().flat_map(|window| window.actions.iter().map(|declared| (&declared.id, &declared.args)));
    let commands = definition.commands.iter().map(|declared| (&declared.id, &declared.args));
    let choices: Vec<String> = windows
        .chain(commands)
        .find(|(id, _)| id.as_str() == action)?
        .1
        .iter()
        .filter_map(|argument| match &argument.schema {
            semio_framework::ArgSchema::String { options, .. } => options.first().map(|option| format!("\"{}\":\"{}\"", argument.id, option.value)),
            _ => None,
        })
        .collect();
    (!choices.is_empty()).then(|| semio_framework_pack_json::from_json_str(&format!("{{{}}}", choices.join(",")), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("the chosen args are JSON"))
}

/// 🎯️ Every action the editor manifest declares must bridge through `command_from_action`, or the
/// shell's Actions pane, its example picker and the canvas gestures all answer `dispatch-failed`.
#[test]
fn every_declared_action_bridges_through_command_from_action() {
    let definition = create_wfc3d_editor();
    let skip = [
        "undo",
        "redo",
        "commitCheckpoint",
        "cancelTypedOperation",
        "hostEvent",
        "exportArtifactDocument",
        "importArtifactDocument",
        "exportMediaFile",
        "exportSnapshotFile",
        "createAlternative",
        "switchAlternative",
        "checkoutCheckpoint",
        "copy",
        "cut",
        "paste",
        "revertToCommand",
        "setHistoryCommandFilter",
        "noteShellCommand",
        "recordTutorial",
        "startIntroduction",
        "startTutorial",
        "setActiveUtility",
        "setActiveTool",
        "interactionSelect",
        "interactionHover",
        "clearSelection",
        "selectAll",
        "setSelectionMode",
        "setInteractionGranularity",
    ];
    let mut bridged = 0;
    let declared = definition.window_kinds.iter().flat_map(|window| window.actions.iter().map(|action| action.id.clone())).chain(definition.commands.iter().map(|command| command.id.clone()));
    for id in declared {
        if skip.contains(&id.as_str()) || semio_plugin::is_tool_run_action_id(id.as_str()) {
            continue;
        }
        let mut args = bridge_args(&id).or_else(|| chosen_args(&definition, &id));
        <Wfc3dEditor as semio_plugin::ArtifactEditor>::command_from_action(&id, &mut args, &mut None).unwrap_or_else(|error| panic!("verb {id} failed to bridge: {}", error.message));
        bridged += 1;
    }
    assert!(bridged >= 10, "expected every declared wfc3d verb to bridge, saw {bridged}");
}

/// 🔗️ Against the shared node-graph record contract (`🧰️framework/🔨️modules/🛠️tool-machine/🧫️fixtures/🧫️node-graph-edit-rows`): every
/// accepted row decodes — `setSlider` and `insertPort` are refused BY NAME, a wfc slot graph has neither inline sliders
/// nor variadic ports — and every refused row (the deleted `setHostSnapshot` and `deleteSelection` included) refuses its
/// whole batch.
#[test]
fn node_graph_rows_follow_the_shared_contract() {
    let document = crate::examples::two_room_corridor::snapshot();
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../../../../../../🧰️framework/🔨️modules/🛠️tool-machine/🧪️tests/🧫️fixtures/🧫️node-graph-edit-rows/🔣️.json")).expect("the node-graph row fixture is JSON");
    for case in fixture["accepted"].as_array().expect("accepted rows") {
        let result = graph_edit_mutations(&document, &serde_json::json!([case["row"].clone()]).to_string());
        match case["row"]["operation"].as_str() {
            Some("setSlider" | "insertPort") => assert_eq!(result.err().map(|fault| fault.code.0), Some("wfc3d.node-graph.row".into()), "{}", case["id"]),
            _ => assert!(result.is_ok(), "{}: {result:?}", case["id"]),
        }
    }
    for case in fixture["refused"].as_array().expect("refused rows") {
        let batch = serde_json::json!([{ "operation": "disconnect", "synapseId": document.edges[0].id }, case["row"].clone()]);
        let Err(fault) = graph_edit_mutations(&document, &batch.to_string()) else { panic!("{} must refuse its batch", case["id"]) };
        assert_eq!(fault.code.0, "wfc3d.node-graph.row", "{}", case["id"]);
    }
}

/// ✂️🗑️ A cut wire is ONE `disconnect-slots` of the document's own edge id; a delete row cuts the named adjacencies and
/// deletes the named slots (each cascading its own wires), once each, and never cuts a wire twice.
#[test]
fn cut_and_delete_rows_land_their_intent_leaves() {
    let document = crate::examples::two_room_corridor::snapshot();
    let edge = document.edges[0].id.clone();
    let cut = graph_edit_mutations(&document, &serde_json::json!([{ "operation": "disconnect", "synapseId": edge }]).to_string()).expect("a cut lowers");
    assert_eq!(cut, vec![disconnect_slots(edge.clone())]);
    let deleted = graph_edit_mutations(&document, &serde_json::json!([{ "operation": "delete", "nodeIds": ["room-b", "ghost"], "synapseIds": [edge, "ghost-wire"] }, { "operation": "disconnect", "synapseId": document.edges[0].id }]).to_string()).expect("a delete lowers");
    assert_eq!(deleted, vec![disconnect_slots(document.edges[0].id.clone()), delete_slot("room-b".into())]);
}

/// 🚚️ The `wfc-graph` window is shared with `wfc2d`, so its staged `move-slot`/`resize-slot` forms
/// offer only `x`/`y` and `width`/`height`. A dispatch that omits the third axis must KEEP the slot's
/// authored `z`/`depth` — a 2d form must not be able to flatten a stack it cannot see.
#[test]
fn a_two_axis_move_or_resize_keeps_the_authored_third_axis() {
    let document = crate::examples::tower_stack::snapshot();
    let authored = document.slots.iter().find(|slot| slot.id == "cantilever").expect("the cantilever exists").clone();
    let config = Wfc3dConfig::default();

    let moved = dispatch(&Wfc3dEditorCommand::MoveSlot { id: "cantilever".into(), x: 9.0, y: 9.0, z: None }, &document, &config).expect("move dispatches");
    assert_eq!(moved.artifact_mutations, vec![move_slot("cantilever".into(), 9.0, 9.0, authored.z)]);

    let resized = dispatch(&Wfc3dEditorCommand::ResizeSlot { id: "cantilever".into(), width: 4.0, height: 5.0, depth: None }, &document, &config).expect("resize dispatches");
    assert_eq!(resized.artifact_mutations, vec![resize_slot("cantilever".into(), 4.0, 5.0, authored.depth)]);
}

/// ⚖️ LAW: this app's one app-owned factory carries ONE roster — `TOOL_IDS`, its
/// `PUBLICATION_CONTRACTS` and its `bounded_first_step_tool_proofs!` rows name exactly the same
/// tools. The framework refuses app registration outright when they drift
/// (`interactive-job.publication-contract` when a lane contract names an unowned tool,
/// `interactive-job.catalog-incomplete` when a migrated command has no owner-local proof), and that
/// refusal is a guest-side `panic!` — so one missing row aborted the whole wfc component at boot and
/// every one of its panes reached `data-shell-error` instead of `data-shell-ready`.
#[test]
fn the_owned_factory_tool_ids_publication_contracts_and_proofs_are_one_exact_roster() {
    use semio_plugin::ArtifactOwnedToolJobFactory;
    let tools: std::collections::BTreeSet<&str> = WFC_3D_RETAINED_TOOL_IDS.iter().copied().collect();
    let publication: std::collections::BTreeSet<&str> = <Wfc3dRetainedCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS.iter().map(|contract| contract.tool_id).collect();
    assert_eq!(publication, tools, "every owned tool declares exactly one publication-lane contract");
    for contract in <Wfc3dRetainedCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS {
        assert!(!contract.lanes.is_empty(), "tool {} declares no publication lane", contract.tool_id);
    }
    let proofs: std::collections::BTreeSet<&str> = <Wfc3dEditor as semio_plugin::ArtifactEditor>::bounded_first_step_tool_proofs().iter().map(|proof| proof.tool_id()).collect();
    assert_eq!(proofs, tools, "every owned tool carries its owner-local bounded reducer proof");
}

/// ⚖️ LAW: every retained tool is a DECLARED `Migrated` action of the BUILT manifest. The framework
/// computes `expected = TOOL_JOB_IDS ∩ migrated_tool_ids(definition)` and refuses any
/// `bounded_first_step_tool_proofs!` row outside it with `interactive-job.catalog-authority` — a
/// guest-side `panic!` at app registration that aborts the whole wfc component, so every wfc pane
/// lands on `data-shell-error`. `commit-fill` reached the roster, the lane contracts and the proofs
/// without any window kind or app-level action ever declaring it, which is exactly that refusal.
/// `window_kind_actions` is the same join the live `AppActionRegistry::from_definition` performs
/// (a window's own rows plus the app-level roster no window claims).
#[test]
fn every_retained_tool_is_a_declared_migrated_action_of_the_built_manifest() {
    let definition = create_wfc3d_editor();
    let declared: std::collections::BTreeMap<String, semio_framework::InteractiveJobClassification> = definition
        .window_kinds
        .iter()
        .flat_map(|window| semio_framework::window_kind_actions(&definition, window))
        .map(|action| (action.id.clone(), action.semantics.execution.interactive_job))
        .chain(definition.commands.iter().map(|command| (command.id.clone(), command.semantics.execution.interactive_job)))
        .collect();
    for tool_id in WFC_3D_RETAINED_TOOL_IDS {
        assert_eq!(
            declared.get(*tool_id),
            Some(&semio_framework::InteractiveJobClassification::Migrated),
            "retained tool '{tool_id}' is declared by no window kind and no app action, so the framework refuses its proof row"
        );
    }
}

/// 🎯️ LAW: the editor declares the artifact kind it edits (the artifact's own `artifact_kind()`), which is
/// what the hub's one open-target rule (`app_opens_kind`, `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🦀️.rs`)
/// pairs with this editor and the viewer of its dialect — so a WFC 3D rule set can be created and opened as a hub document.
#[test]
fn the_editor_declares_the_artifact_kind_it_edits() {
    assert_eq!(create_wfc3d_editor().artifact_kinds, vec![crate::artifact_kind()]);
}

semio_plugin::history_edit_acceptance_law!("wfc", crate::editor::wfc3d::Wfc3dEditor, || semio_plugin::App { definition: crate::editor::wfc3d::create_wfc3d_editor(), examples: Vec::new() }, "../../..");


#[test]
fn example_selection_follows_the_shared_language_neutral_contract() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️example-selection/🔣️.json")).expect("example selection fixture");
    let artifact = fixture["artifacts"].as_array().expect("artifacts").iter().find(|row| row["id"] == "wfc3d").expect("artifact row");
    let examples = [(crate::examples::two_room_corridor::ID, crate::examples::two_room_corridor::snapshot()), (crate::examples::wall_roof_facade_strip::ID, crate::examples::wall_roof_facade_strip::snapshot()), (crate::examples::tower_stack::ID, crate::examples::tower_stack::snapshot())];
    assert_eq!(artifact["examples"], serde_json::json!(examples.iter().map(|(id, _)| *id).collect::<Vec<_>>()));
    for (id, document) in &examples {
        assert_eq!(example_snapshot(id).ok().as_ref(), Some(document), "registered example {id}");
    }
    for case in fixture["cases"].as_array().expect("cases") {
        let selection = case["select"].as_str().expect("selection");
        let index = case["exampleIndex"].as_u64().unwrap_or(0) as usize;
        let input = case["input"].as_str().unwrap_or(examples[index].0);
        let resolved = example_snapshot(input).ok();
        match selection {
            "refuse" => assert!(resolved.is_none(), "{}", case["id"]),
            "named" => assert_eq!(resolved.as_ref(), Some(&examples[index].1), "{}", case["id"]),
            "default" => assert_eq!(resolved.as_ref(), Some(&examples[0].1), "{}", case["id"]),
            other => panic!("unknown selection {other}"),
        }
    }
}

/// 🎨️ The actual mounted adapter admits fresh inferred geometry and hides stale or unbound caches.
#[semio_framework_async_macros::async_test]
async fn mounted_graph3d_preview_is_bound_to_its_render_revision() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let document = crate::examples::two_room_corridor::snapshot();
    let history = semio_plugin::HistoryView::empty();
    let context = semio_plugin::AppRenderOperationContext { app_instance_id: 1, base_revision: semio_framework_job::RevisionId(1), generation: semio_framework_job::Generation(1), canonical_base_revision: [1;32], mounted_policy: semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT };
    let doc = semio_plugin::ArtifactView::with_render_context(&document, &history, semio_plugin::ChildContentView::EMPTY, context, "wfc3d", None).await;
    assert!(doc.operation_optional().is_none());
    let config = Wfc3dConfig::default();
    let cfg = semio_plugin::ConfigView { snapshot: &config, window: None };
    let mut cache = crate::editor::wfc3d::transient::testing::solved_preview(&document);
    cache.source_revision = vec![1;32];
    let render = |doc: &semio_plugin::ArtifactView<'_, crate::Wfc3dSnapshot>, cache: &crate::editor::wfc3d::transient::Wfc3dTransient| {
        let tree = crate::editor::wfc3d::render_with_transient(preview::WFC_3D_PREVIEW_BODY, doc, &cfg, &semio_plugin::TransientView { snapshot: cache, window: None }, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).unwrap();
        tree_json(tree)
    };
    let empty = render(&doc, &Default::default());
    assert_ne!(render(&doc, &cache), empty);
    let changed = semio_plugin::ArtifactView::with_render_context(&document, &history, semio_plugin::ChildContentView::EMPTY, semio_plugin::AppRenderOperationContext { canonical_base_revision: [2;32], ..context }, "wfc3d", None).await;
    assert_eq!(render(&changed, &cache), empty);
    let unbound = semio_plugin::ArtifactView::new(&document, &history);
    assert_eq!(render(&unbound, &cache), empty);
}

/// ⏯️ The streaming selection and render projection fence live fill payloads with both run and render identities.
#[semio_framework_async_macros::async_test]
async fn streamed_live_fill_obeys_the_portable_revision_contract() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️preview-revisions/🔣️.json")).unwrap();
    let document = crate::examples::two_room_corridor::snapshot();
    let history = semio_plugin::HistoryView::empty();
    let config = Wfc3dConfig::default();
    let cfg = semio_plugin::ConfigView { snapshot: &config, window: None };
    let empty = crate::editor::wfc3d::transient::Wfc3dTransient::default();
    let lane = semio_plugin::TransientView { snapshot: &empty, window: None };
    for case in fixture["cases"].as_array().unwrap() {
        let source: Vec<u8> = serde_json::from_value(case["sourceRevision"].clone()).unwrap();
        let revision: Option<[u8;32]> = serde_json::from_value(case["currentRevision"].clone()).unwrap();
        let doc = match revision {
            Some(revision) => semio_plugin::ArtifactView::with_render_context(&document, &history, semio_plugin::ChildContentView::EMPTY, semio_plugin::AppRenderOperationContext { app_instance_id: 1, base_revision: semio_framework_job::RevisionId(1), generation: semio_framework_job::Generation(1), canonical_base_revision: revision, mounted_policy: semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT }, "wfc3d", None).await,
            None => semio_plugin::ArtifactView::new(&document, &history),
        };
        let baseline = crate::editor::wfc3d::render_with_transient(preview::WFC_3D_PREVIEW_BODY, &doc, &cfg, &lane, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).unwrap();
        let payload = crate::editor::wfc3d::modes::edit::tools::fill::Wfc3dFillTickPayload { source_revision: source.clone(), assignments: document.slots.iter().map(|slot| (slot.id.clone(), Some(document.tiles[0].id.clone()))).collect(), contradiction: false, done: false, trace: Vec::new(), ..Default::default() };
        let identity = semio_framework_tool_run::ToolRunIdentity::new(semio_framework_tool_run::ToolRunId { app_instance_id: 1, run: 9 }, source.try_into().unwrap_or([9;32]));
        let mut run = semio_plugin::ToolRunView::new("fill", identity, semio_framework_tool_run::ToolRunState::Running);
        run.payload = Some(semio_framework_value::factory::SharedOriginalStorage::from_cold(crate::editor::wfc3d::modes::edit::tools::fill::encode_fill_payload(&payload)));
        let mut doc = doc.with_tool_run(Some(run));
        let decoded = doc.tool_run().filter(|run| revision.is_some_and(|current| current == run.identity.base_revision)).and_then(|run| preview::select_fill_payload(&run.tool_id,run.state,&run.identity.base_revision,std::io::Cursor::new(run.payload.as_deref()?)));
        let actual = crate::editor::wfc3d::render_body_with_payload(preview::WFC_3D_PREVIEW_BODY, &document, &config, &empty, decoded, revision, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).unwrap();
        let different = tree_json(actual) != tree_json(baseline);
        retire_run(doc.take_tool_run().expect("the run is bound"));
        assert_eq!(different, case["visible"].as_bool().unwrap(), "{}", case["id"]);
    }
}

/// 🏁️ The assignments of a tick are the state of every slot it names, while the run solves and when it completes; the trace is history and changes nothing drawn.
#[test]
fn a_live_preview_shows_the_assignments_of_its_tick_and_never_its_trace() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use crate::editor::wfc3d::modes::edit::tools::fill::{Wfc3dFillTickPayload, Wfc3dFillTraceEvent};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️completed-preview/🔣️.json")).unwrap();
    let document = crate::examples::two_room_corridor::snapshot();
    let config = Wfc3dConfig::default();
    let revision = [7;32];
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let drawn = |payload: Wfc3dFillTickPayload| tree_json(crate::editor::wfc3d::render_body_with_payload(preview::WFC_3D_PREVIEW_BODY, &document, &config, &Wfc3dTransient::default(), Some(payload), Some(revision), &view).unwrap());
    for case in fixture["cases"].as_array().unwrap() {
        let tile = |field: &str| document.tiles[case[field].as_u64().unwrap() as usize].id.clone();
        let slot = document.slots[0].id.clone();
        let payload = |assigned: String, trace: Vec<Wfc3dFillTraceEvent>| Wfc3dFillTickPayload { source_revision: revision.to_vec(), assignments: [(slot.clone(), Some(assigned))].into_iter().collect(), done: case["done"].as_bool().unwrap(), trace, ..Default::default() };
        let trace = vec![Wfc3dFillTraceEvent { slot_id: slot.clone(), tile_id: tile("traced"), discarded: case["discarded"].as_bool().unwrap() }];
        let actual = drawn(payload(tile("assigned"), trace));
        assert_eq!(actual, drawn(payload(tile("assigned"), Vec::new())), "{}", case["id"]);
        assert_ne!(actual, drawn(payload(tile("traced"), Vec::new())), "{}", case["id"]);
    }
}

#[test]
fn finalized_fill_keeps_its_complete_payload_until_transient_handoff() {
    use crate::editor::wfc3d::modes::edit::tools::fill::{self, Wfc3dFillTickPayload};
    use semio_framework_tool_run::{ToolRunId, ToolRunIdentity, ToolRunState};
    let revision = [7; 32];
    for (state, done, visible) in [(ToolRunState::Finalized, true, true), (ToolRunState::Finalized, false, false), (ToolRunState::Aborted, true, false), (ToolRunState::Faulted, true, false), (ToolRunState::Aborting, false, false)] {
        let payload = Wfc3dFillTickPayload { source_revision: revision.to_vec(), done, ..Default::default() };
        let mut run = semio_plugin::ToolRunView::new("fill", ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, revision), state);
        run.payload = Some(semio_framework_value::factory::SharedOriginalStorage::from_cold(fill::encode_fill_payload(&payload)));
        assert_eq!(preview::select_fill_payload(&run.tool_id,run.state,&run.identity.base_revision,std::io::Cursor::new(run.payload.as_deref().unwrap())).is_some(), visible, "{state:?}");
        retire_run(run);
    }
}

#[test]
fn streamed_fill_wire_matches_native_codec_and_rejects_duplicate_members() {
    use crate::editor::wfc3d::modes::edit::tools::fill::{self, Wfc3dFillTickPayload, Wfc3dFillTraceEvent};
    let payload = Wfc3dFillTickPayload { source_revision: vec![7; 32], assignments: [("a".into(), Some("tile".into())), ("b".into(), None)].into_iter().collect(), contradiction: false, done: true, trace: vec![Wfc3dFillTraceEvent { slot_id: "a".into(), tile_id: "tile".into(), discarded: false }], delta: true, run: 42, revision: 9, base: 8, removed: vec!["c".into()], decided: 1, counts: [("b".into(), 3)].into_iter().collect(), active: Some("b".into()), wave: vec!["a".into()], conflict: None, undone: vec!["c".into()], part: 0, parts: 0 };
    let bytes = fill::encode_fill_payload(&payload);
    assert_eq!(preview::decode_original_fill(std::io::Cursor::new(&bytes)), fill::decode_fill_payload(&bytes));
    let duplicate = br#"{"sourceRevision":[],"assignments":{"a":null,"a":null},"contradiction":false,"done":true}"#;
    assert!(preview::decode_original_fill(std::io::Cursor::new(duplicate)).is_none());
    let unknown = br#"{"sourceRevision":[],"assignments":{},"contradiction":false,"done":true,"extra":1}"#;
    assert!(preview::decode_original_fill(std::io::Cursor::new(unknown)).is_none());
}

/// 🌳️ Projects a rendered tree through the fixture transport; its retained page children cannot be serialized directly.
fn tree_json(tree: semio_plugin::ComponentTree) -> serde_json::Value {
    serde_json::from_str(&semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).expect("the fixture tree projects")).expect("the projection is JSON")
}

/// ♻️ Retires both shared original storages a tool run holds instead of dropping them live.
fn retire_run(run: semio_plugin::ToolRunView) {
    use semio_framework_value::retirement::arc_custody::original::SharedOriginalRelease;
    let semio_plugin::ToolRunView { provisional_entities, payload, .. } = run;
    if let SharedOriginalRelease::Original(mut original) = provisional_entities.retire() {
        drop(original.take_value());
    }
    if let Some(storage) = payload {
        if let SharedOriginalRelease::Original(mut original) = storage.retire() {
            drop(original.take_value());
        }
    }
}

#[semio_framework_async_macros::async_test]
async fn the_artifact_panel_is_only_the_artifact_tree() {
    use semio_plugin::PluginApp as _;
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let mut scope = semio_plugin::artifact_app_laws::OriginalFixtureScope::admit();
    let mut app = semio_plugin::artifact_app_laws::new_app_with_registry::<semio_plugin::EditorApp<crate::editor::wfc3d::Wfc3dEditor>>(|| semio_plugin::App { definition: crate::editor::wfc3d::create_wfc3d_editor(), examples: Vec::new() }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(semio_plugin::artifact_app_laws::meta("local").instance_id).await;
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app, "wfc.wfc3d.artifact", &view, scope.cx()).await.expect("the artifact body renders");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("the app closes");
    assert!(json.contains("\"type\":\"tree\""), "{json}");
}


/// 🚫️ A required argument that is absent is REFUSED with the localized `wfc3d.args.missing` notice — the bridge never
/// substitutes a zero, an empty id or `allowed: true` for what the form did not send.
#[test]
fn a_missing_required_argument_is_refused_with_a_localized_notice() {
    for action in ["create-slot", "delete-slot", "move-slot", "resize-slot", "connect-slots", "pin-slot", "create-tile", "change-tile-weight", "change-tile-media", "create-rule", "change-rule", "change-edge", "change-seed", "change-solver", "change-orbit", "setActiveExample"] {
        let fault = <Wfc3dEditor as ArtifactEditor>::command_from_action(action, &mut None, &mut None).expect_err(action);
        assert_eq!(fault.code.0, "wfc3d.args.missing", "{action}");
    }
    let notices = <Wfc3dEditor as ArtifactEditor>::fault_notices();
    let notice = notices.iter().find(|(code, _)| *code == "wfc3d.args.missing").expect("the refusal is a registered notice");
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        assert!(!notice.1.resolve(semio_ui_locale::Terminology::Native, locale).is_empty());
    }
    let mut args = Some(semio_framework_pack_json::from_json_str(r#"{"id":"r","tileAId":"a","tileBId":"b"}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    assert_eq!(<Wfc3dEditor as ArtifactEditor>::command_from_action("create-rule", &mut args, &mut None).expect_err("allowed is required").code.0, "wfc3d.args.missing");
}

/// 🧊️ Elevation and depth are authored end to end: the form args reach the commands and the commands reach the mutations.
#[test]
fn z_and_depth_are_carried_from_the_form_to_the_mutations() {
    let document = document();
    let config = Wfc3dConfig::default();
    let mut args = bridge_args("create-slot");
    let created = <Wfc3dEditor as ArtifactEditor>::command_from_action("create-slot", &mut args, &mut None).expect("create-slot bridges");
    assert!(matches!(created, Wfc3dEditorCommand::CreateSlot { z, depth, .. } if z == 2.0 && depth == 3.0));
    let emit = dispatch(&created, &document, &config).expect("dispatches");
    let (applied, _) = vcs::apply_mutation(&document, &emit.artifact_mutations[0]).expect("applies");
    let slot = applied.slots.iter().find(|slot| slot.id == "s").expect("created");
    assert_eq!((slot.z, slot.depth), (2.0, 3.0));
    let mut args = Some(semio_framework_pack_json::from_json_str(r#"{"id":"room-a","x":0,"y":0,"z":4.5}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let moved = <Wfc3dEditor as ArtifactEditor>::command_from_action("move-slot", &mut args, &mut None).expect("move bridges");
    assert_eq!(dispatch(&moved, &document, &config).expect("dispatches").artifact_mutations, vec![move_slot("room-a".into(), 0.0, 0.0, 4.5)]);
    let mut args = Some(semio_framework_pack_json::from_json_str(r#"{"id":"room-a","width":1,"height":1,"depth":2.5}"#, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
    let resized = <Wfc3dEditor as ArtifactEditor>::command_from_action("resize-slot", &mut args, &mut None).expect("resize bridges");
    assert_eq!(dispatch(&resized, &document, &config).expect("dispatches").artifact_mutations, vec![resize_slot("room-a".into(), 1.0, 1.0, 2.5)]);
}

/// 🎨️ A tile's media is authored from a primitive, a share of the slot box and a colour — never only reset.
#[test]
fn tile_media_is_authored_from_a_primitive_a_size_and_a_colour() {
    use crate::schema::snapshot::{Color, TileMedia3d};
    let TileMedia3d::Mesh { positions, indices, color } = primitive_media("box", [0.5, 1.0, 0.25], parse_media_color("#336699cc").expect("colour parses")).expect("a box builds") else { panic!("inline media") };
    assert_eq!(color, Some(Color { r: 0x33, g: 0x66, b: 0x99, a: 0xcc }));
    assert_eq!(indices.len(), 36);
    let maxima = positions.chunks(3).fold([0.0f64; 3], |mut maxima, corner| { (0..3).for_each(|axis| maxima[axis] = maxima[axis].max(corner[axis])); maxima });
    assert_eq!(maxima, [0.5, 1.0, 0.25]);
    for shape in WFC_3D_MEDIA_SHAPES {
        assert!(primitive_media(shape, [1.0; 3], None).is_ok(), "{shape}");
    }
    assert!(primitive_media("sphere", [1.0; 3], None).is_err());
    assert!(primitive_media("box", [0.0, 1.0, 1.0], None).is_err());
    assert!(parse_media_color("336699").is_err());
    assert_eq!(parse_media_color("").expect("no tint"), None);
    let document = document();
    let emit = dispatch(&Wfc3dEditorCommand::ChangeTileMedia { tile_id: "room".into(), shape: "wedge".into(), width: 1.0, height: 1.0, depth: 1.0, color: String::new() }, &document, &Wfc3dConfig::default()).expect("dispatches");
    let (applied, _) = vcs::apply_mutation(&document, &emit.artifact_mutations[0]).expect("applies");
    assert_eq!(applied.tiles.iter().find(|tile| tile.id == "room").map(|tile| tile.media.clone()), Some(crate::unit_wedge_media(None)));
}

/// ↩️ The example picker is ONE undoable edit: its leaves rebuild the example from the authored document, and re-picking
/// the document already held emits nothing.
#[test]
fn the_example_picker_is_one_undoable_edit_and_never_a_silent_reload() {
    use protocol::ColdMutation;
    let mut authored = crate::examples::two_room_corridor::snapshot();
    authored.solver.max_attempts += 6;
    authored.seed = 99;
    authored.slots.truncate(1);
    authored.edges.clear();
    let config = Wfc3dConfig::default();
    let emit = dispatch(&Wfc3dEditorCommand::SetActiveExample { example_id: crate::examples::tower_stack::ID.into() }, &authored, &config).expect("dispatches");
    assert!(emit.effects.is_empty(), "no out-of-ledger document load");
    assert!(!emit.artifact_mutations.is_empty());
    let mut current = authored.clone();
    let mut inverses = Vec::new();
    for leaf in &emit.artifact_mutations {
        inverses.push(leaf.inverse(&current).expect("every leaf inverts"));
        current = vcs::apply_mutation(&current, leaf).expect("every leaf applies").0;
    }
    assert_eq!(current, crate::examples::tower_stack::snapshot());
    for inverse in inverses.into_iter().rev() {
        for leaf in inverse {
            current = vcs::apply_mutation(&current, &leaf).expect("every inverse applies").0;
        }
    }
    assert_eq!(current, authored, "undo restores the authored work");
    let held = crate::examples::tower_stack::snapshot();
    assert!(dispatch(&Wfc3dEditorCommand::SetActiveExample { example_id: crate::examples::tower_stack::ID.into() }, &held, &config).expect("dispatches").artifact_mutations.is_empty());
    assert!(dispatch(&Wfc3dEditorCommand::SetActiveExample { example_id: String::new() }, &authored, &config).expect("dispatches").artifact_mutations.is_empty(), "No example never wipes authored work");
}

/// 🎥️ The orbit pose is persisted in the pane config and reaches the preview camera; a pick selects the slot.
#[test]
fn the_orbit_pose_drives_the_preview_camera_and_a_pick_selects_a_slot() {
    use serde_json::Value;
    let document = document();
    let framed: Value = serde_json::from_str(&preview::orbit_camera_json(&document, &preview::OrbitPose::default())).expect("camera json");
    let orbit = preview::OrbitPose { target: [1.0, 2.0, 3.0], yaw: 0.0, pitch: 0.0, distance: 10.0 };
    let orbited: Value = serde_json::from_str(&preview::orbit_camera_json(&document, &orbit)).expect("camera json");
    assert_ne!(framed["position"], orbited["position"]);
    assert_eq!(orbited["target"], serde_json::json!([1.0, 2.0, 3.0]));
    assert_eq!(orbited["position"], serde_json::json!([1.0, -8.0, 3.0]));
    let picked = preview::selectable_ids(&document, &["slot:room-a".to_string(), "slot:ghost".to_string()]);
    assert_eq!(picked, vec!["slot:room-a".to_string()], "only slots the document declares can be picked");
    let emit = dispatch(&Wfc3dEditorCommand::ChangeOrbit { target_x: 1.0, target_y: 2.0, target_z: 3.0, yaw: 0.5, pitch: 0.4, distance: 9.0 }, &document, &Wfc3dConfig::default()).expect("dispatches");
    assert!(matches!(emit.config_mutations.as_slice(), [Wfc3dConfigMutation::ChangeOrbit(_)]));
}

/// 📢️ The published notice table keeps every framework rule, so the component's `describe` never refuses it.
#[test]
fn the_fault_notice_table_is_publishable() {
    let table = semio_framework::fault_notice_definitions(<Wfc3dEditor as semio_plugin::ArtifactEditor>::fault_notices());
    assert_eq!(semio_framework::validate_fault_notices(&table), []);
}

/// 🪪️ The component's own registration of this editor accepts its notices and every tool's cancellation proof, so `describe` never refuses it.
#[test]
fn the_editor_registers_like_the_component_does() {
    let _registration = semio_plugin::plugin_app_close_prelude::editor_registration::<crate::editor::wfc3d::Wfc3dEditor>(crate::editor::wfc3d::create_wfc3d_editor());
}

//#region 🧺️Batch
fn scoped(command: &Wfc3dEditorCommand, document: &Wfc3dSnapshot, scope: &Wfc3dCommandScope) -> Result<Emit<Wfc3dMutation, Wfc3dConfigMutation>, Fault> {
    command_emit_scoped(command, document, &Wfc3dConfig::default(), "", scope)
}

fn selecting(targets: &[&str]) -> Wfc3dCommandScope {
    Wfc3dCommandScope { selected: targets.iter().map(|target| (*target).to_owned()).collect(), ..Default::default() }
}

fn applied(document: &Wfc3dSnapshot, mutations: &[Wfc3dMutation]) -> Wfc3dSnapshot {
    mutations.iter().fold(document.clone(), |current, mutation| vcs::apply_mutation(&current, mutation).expect("the batch applies").0)
}

/// 🧺️ One batch command over the selection is one emission, so one undo step, and it skips selected edges and tiles.
#[test]
fn a_batch_command_edits_every_selected_slot_in_one_emission() {
    let document = document();
    let scope = selecting(&["slot:room-a", "slot:room-b", "edge:edge-corridor-b", "tile:room"]);
    let pinned = scoped(&Wfc3dEditorCommand::PinSlots { ids: Vec::new(), tile_id: "room".into() }, &document, &scope).expect("pin");
    let after = applied(&document, &pinned.artifact_mutations);
    assert!(after.slots.iter().all(|slot| (slot.pinned_tile_id.as_deref() == Some("room")) == ["room-a", "room-b"].contains(&slot.id.as_str())));
    let restricted = scoped(&Wfc3dEditorCommand::RestrictSlots { ids: Vec::new(), tile_ids: vec!["corridor".into()] }, &after, &scope).expect("restrict");
    let narrowed = applied(&after, &restricted.artifact_mutations);
    for slot in narrowed.slots.iter().filter(|slot| ["room-a", "room-b"].contains(&slot.id.as_str())) {
        assert_eq!((slot.pinned_tile_id.as_deref(), slot.restricted_tile_ids.clone()), (None, vec!["corridor".to_owned()]), "a pin outside the restriction is dropped");
    }
    let released = scoped(&Wfc3dEditorCommand::ReleaseSlots { ids: Vec::new() }, &narrowed, &scope).expect("release");
    assert!(applied(&narrowed, &released.artifact_mutations).slots.iter().all(|slot| !["room-a", "room-b"].contains(&slot.id.as_str()) || (slot.pinned_tile_id.is_none() && slot.restricted_tile_ids.is_empty())));
    let everything = document.tiles.iter().map(|tile| tile.id.clone()).collect();
    let lifted = scoped(&Wfc3dEditorCommand::RestrictSlots { ids: Vec::new(), tile_ids: everything }, &narrowed, &scope).expect("restrict to all");
    assert!(applied(&narrowed, &lifted.artifact_mutations).slots.iter().all(|slot| slot.restricted_tile_ids.is_empty()), "restricting to every tile is no restriction");
}

/// 📌️ A restriction outlives every attempt to pin past it: one slot or several, the edit is refused whole.
#[test]
fn a_pin_past_a_restriction_is_refused_whole() {
    let mut document = document();
    for slot in document.slots.iter_mut().filter(|slot| slot.id == "room-a") {
        slot.pinned_tile_id = None;
        slot.restricted_tile_ids = vec!["corridor".into()];
    }
    let scope = selecting(&["slot:room-a", "slot:room-b"]);
    for command in [Wfc3dEditorCommand::PinSlot { id: "room-a".into(), tile_id: "room".into() }, Wfc3dEditorCommand::PinSlots { ids: Vec::new(), tile_id: "room".into() }] {
        let Err(fault) = scoped(&command, &document, &scope) else { panic!("{command:?} would pass the restriction") };
        assert_eq!(fault.code.0, "wfc3d.slot.tile-excluded");
    }
}

#[test]
fn a_batch_command_without_a_slot_is_a_named_fault() {
    let document = document();
    for command in [Wfc3dEditorCommand::PinSlots { ids: Vec::new(), tile_id: "room".into() }, Wfc3dEditorCommand::ReleaseSlots { ids: Vec::new() }, Wfc3dEditorCommand::CollapseSelectedSlots { ids: Vec::new() }, Wfc3dEditorCommand::SelectNeighbours { ids: Vec::new() }] {
        let Err(fault) = scoped(&command, &document, &selecting(&["tile:room"])) else { panic!("{command:?} needs a slot") };
        assert_eq!(fault.code.0, "wfc3d.selection.empty");
    }
}

/// 🧷️ Keeping turns exactly what the preview shows into pins, for the selection or for everything.
#[test]
fn keeping_the_preview_pins_the_shown_tiles() {
    let document = document();
    let shown: std::collections::BTreeMap<String, String> = document.slots.iter().map(|slot| (slot.id.clone(), "room".to_owned())).collect();
    let all = Wfc3dCommandScope { shown: shown.clone(), ..Default::default() };
    let emit = scoped(&Wfc3dEditorCommand::KeepPreview { ids: Vec::new() }, &document, &all).expect("keep");
    assert_eq!(emit.artifact_mutations.len(), 1, "a kept solution is one mutation, so one undo step");
    let kept = applied(&document, &emit.artifact_mutations);
    assert!(kept.slots.iter().all(|slot| slot.pinned_tile_id.as_deref() == Some("room")));
    assert!(scoped(&Wfc3dEditorCommand::KeepPreview { ids: Vec::new() }, &kept, &all).expect("keep again").artifact_mutations.is_empty(), "nothing moves, nothing is recorded");
    let stale = Wfc3dCommandScope { stale: true, ..Default::default() };
    let Err(fault) = scoped(&Wfc3dEditorCommand::KeepPreview { ids: Vec::new() }, &document, &stale) else { panic!("an old solve is not kept") };
    assert_eq!(fault.code.0, "wfc3d.preview.stale");
    let one = Wfc3dCommandScope { shown, selected: vec!["slot:room-a".into()], ..Default::default() };
    assert_eq!(scoped(&Wfc3dEditorCommand::KeepPreview { ids: Vec::new() }, &document, &one).expect("keep").artifact_mutations.len(), 1);
    let Err(fault) = scoped(&Wfc3dEditorCommand::KeepPreview { ids: Vec::new() }, &document, &Wfc3dCommandScope::default()) else { panic!("nothing is shown") };
    assert_eq!(fault.code.0, "wfc3d.preview.nothing-shown");
}

#[test]
fn selecting_neighbours_and_changing_the_view_leave_the_document_alone() {
    let document = document();
    for command in [Wfc3dEditorCommand::SelectNeighbours { ids: Vec::new() }, Wfc3dEditorCommand::SelectConnected { ids: Vec::new() }, Wfc3dEditorCommand::CollapseSelectedSlots { ids: Vec::new() }] {
        let emit = scoped(&command, &document, &Wfc3dCommandScope { window_id: Some("window-1".into()), ..selecting(&["slot:room-a"]) }).expect("host only");
        assert!(emit.artifact_mutations.is_empty() && emit.config_mutations.is_empty() && !emit.effects.is_empty(), "{command:?}");
    }
    let view = scoped(&Wfc3dEditorCommand::ChangeView { view_mode: "isolate".into(), neighbour_depth: Some(2) }, &document, &Wfc3dCommandScope::default()).expect("view");
    assert!(view.artifact_mutations.is_empty());
    assert_eq!(view.config_mutations.len(), 1);
    assert!(scoped(&Wfc3dEditorCommand::ChangeView { view_mode: "hidden".into(), neighbour_depth: None }, &document, &Wfc3dCommandScope::default()).is_err());
}
//#endregion 🧺️Batch

/// 🎬️ The graph window follows the live run tick by tick, as the preview does.
#[test]
fn the_graph_body_follows_the_ticks_of_a_run() {
    use crate::editor::wfc3d::modes::edit::tools::fill::Wfc3dFillTickPayload;
    use crate::editor::wfc3d::modes::edit::windows::graph::GraphRunPhase;
    use semio_framework_tool_run::ToolRunState;
    let document = document();
    let transient = crate::editor::wfc3d::transient::Wfc3dTransient::default();
    let slot = document.slots[0].id.clone();
    let tile = document.tiles[0].id.clone();
    let first = Wfc3dFillTickPayload { assignments: document.slots.iter().map(|slot| (slot.id.clone(), None)).collect(), counts: [(slot.clone(), 2)].into_iter().collect(), ..Default::default() };
    let mut second = first.clone();
    second.assignments.insert(slot.clone(), Some(tile.clone()));
    second.counts.clear();
    second.active = Some(slot.clone());
    let before = crate::editor::wfc3d::graph_run(&document, &transient, Some(&first), Some(ToolRunState::Running));
    let after = crate::editor::wfc3d::graph_run(&document, &transient, Some(&second), Some(ToolRunState::Paused));
    assert_eq!((before.phase, before.open.get(&slot)), (GraphRunPhase::Solving, Some(&2)));
    assert_eq!((after.phase, after.collapsed.get(&slot), after.active.as_ref()), (GraphRunPhase::Paused, Some(&tile), Some(&slot)));
    second.done = true;
    assert_eq!(crate::editor::wfc3d::graph_run(&document, &transient, Some(&second), Some(ToolRunState::Complete)).phase, GraphRunPhase::Finished);
}

/// ⌨️ Every hand action and run control is reachable by its chord, as the shared fixture lists them.
#[test]
fn the_editor_is_operable_by_keyboard_alone() {
    let chords: serde_json::Value = serde_json::from_str(include_str!("../../⌨️keyboard/🧫️fixtures/⌨️chords.json")).expect("the chord fixture parses");
    let app = crate::editor::wfc3d::create_wfc3d_editor();
    let bound: Vec<(String, String)> = app.keybindings.iter().map(|binding| (binding.keys.clone(), binding.action.action.clone())).collect();
    for entry in chords["editor"].as_array().expect("editor chords") {
        let expected = (entry["keys"].as_str().unwrap().to_string(), entry["action"].as_str().unwrap().to_string());
        assert!(bound.contains(&expected), "{expected:?} is bound");
    }
}

/// 🔲️ The preview pane offers the rectangle and lasso drags, under the host's ids.
#[test]
fn the_preview_declares_the_selection_utilities() {
    let app = crate::editor::wfc3d::create_wfc3d_editor();
    let declared: Vec<&str> = app.utilities.iter().map(|utility| utility.id.as_str()).collect();
    assert_eq!(declared, vec!["select", "selectLasso"]);
}

/// 🚧️ No declared action of this editor leads nowhere.
#[semio_framework_async_macros::async_test]
async fn every_declared_action_has_a_handler() {
    semio_plugin::artifact_app_laws::assert_every_declared_action_has_a_handler::<semio_plugin::EditorApp<Wfc3dEditor>>(create_wfc3d_editor).await;
}

/// 👥️ One person takes an edit back while another has made theirs: both replicas show the same document and history, a pin
/// that depends on the lifted restriction is skipped with a warning, a pin elsewhere stays, and two slots added at the same
/// time are both there.
#[semio_framework_async_macros::async_test]
async fn undo_beside_another_persons_edit_keeps_replicas_converged() {
    let restrict = Wfc3dEditorCommand::RestrictSlots { ids: vec!["room-a".into()], tile_ids: vec!["corridor".into()] };
    let lift = Wfc3dEditorCommand::ReleaseSlots { ids: vec!["room-a".into()] };
    let pin = |id: &str| Wfc3dEditorCommand::PinSlot { id: id.into(), tile_id: "room".into() };
    let slot = |id: &str, x: f64| Wfc3dEditorCommand::CreateSlot { id: id.into(), x, y: 0.0, z: 0.0, width: 1.0, height: 1.0, depth: 1.0 };
    for (channel, setup, first, second) in [
        ("mem://wfc3d-undo-dependent", vec![restrict.clone()], lift.clone(), pin("room-a")),
        ("mem://wfc3d-undo-independent", vec![restrict], lift, pin("room-b")),
        ("mem://wfc3d-undo-two-adds", Vec::new(), slot("room-c", 3.0), slot("room-d", 4.0)),
    ] {
        semio_plugin::artifact_app_laws::assert_undo_keeps_replicas_converged::<semio_plugin::EditorApp<Wfc3dEditor>, _, _, _>(
            channel,
            || std::future::ready(semio_plugin::App { definition: create_wfc3d_editor(), examples: Vec::new() }),
            &semio_plugin::artifact_app_laws::UndoMergePair { setup, first, second },
            |app| app.snapshot().expect("snapshot"),
            semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT,
            &mut semio_plugin::artifact_app_laws::fixture_identity(),
        )
        .await;
    }
}

/// ⏳️ A request made while a cancelled run is still closing is answered with a notice in both languages, never dropped.
#[test]
fn a_request_while_a_cancelled_run_closes_is_answered_with_a_notice() {
    use crate::editor::wfc3d::modes::edit::tools::fill::problem::Wfc3dClosingRuns;
    let document = document();
    let scope = Wfc3dCommandScope { instance: 42_000, window_id: Some("preview-1".into()), ..selecting(&["slot:room-a"]) };
    Wfc3dClosingRuns::set(42_000, true);
    for command in [Wfc3dEditorCommand::Solve, Wfc3dEditorCommand::CollapseSelectedSlots { ids: Vec::new() }] {
        let Err(fault) = scoped(&command, &document, &scope) else { panic!("{command:?} must be answered") };
        assert_eq!(fault.code.0, "wfc3d.run.closing");
    }
    let (_, label) = <Wfc3dEditor as ArtifactEditor>::fault_notices().iter().find(|(code, _)| *code == "wfc3d.run.closing").expect("a notice");
    for locale in [semio_ui_locale::Locale::En, semio_ui_locale::Locale::De] {
        assert!(!label.resolve(semio_ui_locale::Terminology::Native, locale).is_empty());
    }
    Wfc3dClosingRuns::set(42_000, false);
    assert!(scoped(&Wfc3dEditorCommand::Solve, &document, &scope).is_ok());
}

/// 📷️ The camera the 3d host reports is kept as the pane's view and published back as the same camera, so the view never
/// jumps back to an older pose; it edits nothing.
#[test]
fn the_shell_camera_is_kept_and_published_back_unchanged() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎥️shell-camera.json")).expect("shell camera cases");
    for case in fixture["cases"].as_array().expect("cases") {
        let mut args = Some(semio_framework_pack_json::from_json_str::<semio_framework_value::DslValue>(&case["camera"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).map(|camera| semio_framework::dsl_value!({ "windowId": case["windowId"].as_str().expect("window"), "camera": camera })).expect("args"));
        let command = <Wfc3dEditor as ArtifactEditor>::command_from_action("setCamera", &mut args, &mut None).expect("the shell's form bridges");
        let emit = dispatch(&command, &document(), &Wfc3dConfig::default()).expect("the camera is view state");
        assert!(emit.artifact_mutations.is_empty(), "{}", case["id"]);
        let [Wfc3dConfigMutation::ChangeOrbit(orbit)] = emit.config_mutations.as_slice() else { panic!("{}: one orbit", case["id"]) };
        let pose = preview::OrbitPose { target: [orbit.target_x, orbit.target_y, orbit.target_z], yaw: orbit.yaw, pitch: orbit.pitch, distance: orbit.distance };
        let camera: serde_json::Value = serde_json::from_str(&preview::orbit_camera_json(&document(), &pose)).expect("camera json");
        for key in ["position", "target"] {
            for axis in 0..3 {
                let (published, reported) = (camera[key][axis].as_f64().expect("axis"), case["camera"][key][axis].as_f64().expect("axis"));
                assert!((published - reported).abs() < 1e-6, "{} {key} {axis}: {published} {reported}", case["id"]);
            }
        }
    }
}

/// 📏️ A file the picker hands over and the finished result of the largest document both fit the wire of their command.
#[test]
fn the_largest_file_and_result_fit_their_command_wire() {
    let cells = semio_s_artifact_wfc_3d_snapshot::standards::v1::subsets::any::schema::snapshot::pack_slot_words(&vec![1; 65_536]);
    let result = semio_framework_pack_json::to_json_string(&crate::editor::wfc3d::transient::SetSolve { cells, contradiction: false, source_revision: vec![255; 32] });
    for command in [Wfc3dEditorCommand::CommitFill { payload_json: result }, Wfc3dEditorCommand::ImportMediaFile { name: "problem.json".into(), payload: "a".repeat(crate::editor::wfc3d::media::WFC_3D_FILE_BYTES as usize) }] {
        let wire = protocol::OpBinary::encode_op(&command).expect("the command encodes").len();
        assert!(wire > semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM && wire <= wfc3d_command_wire_maximum(&command), "{wire}");
    }
}

/// 🕸️ The window the run names beside its home window is the graph window.
#[test]
fn the_fill_run_repaints_the_graph_window() {
    assert_eq!(crate::editor::wfc3d::modes::edit::tools::fill::GRAPH_WINDOW, graph::WFC_GRAPH_WINDOW);
}
