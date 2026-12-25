//! 🧪️ The editor surface — identity, the two-window manifest, and one dispatch per command.

use crate::editor::wfc2d::config::Wfc2dConfigMutation;
use crate::editor::wfc2d::modes::edit;
use crate::{editor::wfc2d::transient::Wfc2dTransient, editor::wfc2d::transient::Wfc2dTransientMutation};
use crate::{mutations::delete_slot, mutations::disconnect_slots};
use crate::{Wfc2dMutation, Wfc2dSnapshot, WFC_2D_DOCUMENT_SCHEMA};
use semio_plugin::Effect;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::InteractiveJobClassification;
use crate::editor::wfc2d::{create_wfc2d_editor, wfc2d_example_document, Wfc2dEditor, Wfc2dEditorCommand};
use crate::editor::wfc2d::Wfc2dRetainedCommandJobFactory;
use crate::editor::wfc2d::config::Wfc2dConfig;
use crate::editor::wfc2d::modes::edit::windows::{graph, preview};
use semio_plugin::ArtifactEditor;

fn dispatch(command: &Wfc2dEditorCommand, document: &crate::Wfc2dSnapshot, config: &Wfc2dConfig) -> Result<semio_plugin::Emit<crate::Wfc2dMutation, crate::editor::wfc2d::config::Wfc2dConfigMutation>, semio_plugin::Fault> {
    crate::editor::wfc2d::dispatch(command, document, config, "")
}

#[test]
fn editor_binds_the_artifact_dialect() {
    assert_eq!(Wfc2dEditor::DIALECT.artifact_kind, crate::WFC_2D_DOCUMENT_SCHEMA);
    assert_eq!(Wfc2dEditor::reference_birth().expect("explicit reference snapshot producer")().expect("the reference snapshot births"), crate::examples::two_room_corridor::document());
}

#[test]
fn editor_manifest_declares_both_windows() {
    let definition = create_wfc2d_editor();
    assert_eq!(definition.id, "s.wfc.wfc2d@1/*#editor");
    let ids: Vec<&str> = definition.window_kinds.iter().map(|window| window.id.as_str()).collect();
    assert!(ids.contains(&graph::WFC_GRAPH_WINDOW));
    assert!(ids.contains(&preview::WFC_2D_PREVIEW_WINDOW));
}

/// 🗜️ The packed cells that give `document`'s slots the named tiles.
fn cells(document: &crate::schema::snapshot::Wfc2dSnapshot, assigned: &[(&str, &str)]) -> String {
    crate::editor::wfc2d::transient::packed_cells(document.slots.iter().map(|slot| slot.id.as_str()), document.tiles.iter().map(|tile| tile.id.as_str()), |slot| assigned.iter().find(|(id, _)| *id == slot).map(|(_, tile)| *tile))
}

/// ✏️ Every document verb dispatches to exactly one artifact mutation.
#[test]
fn every_document_command_emits_one_mutation() {
    let document = crate::examples::two_room_corridor::document();
    let config = Wfc2dConfig::default();
    let commands = [
        Wfc2dEditorCommand::ChangeSeed { seed: 11 },
        Wfc2dEditorCommand::ChangeSolver { heuristic: "scanline".into(), max_backtracks: None, restart: "never".into(), restart_base: None, restart_factor: None, max_attempts: 1 },
        Wfc2dEditorCommand::CreateSlot { id: "room-c".into(), x: 6.0, y: 0.0, width: 2.0, height: 2.0 },
        Wfc2dEditorCommand::DeleteSlot { id: "room-b".into() },
        Wfc2dEditorCommand::MoveSlot { id: "room-a".into(), x: 1.0, y: 1.0 },
        Wfc2dEditorCommand::ResizeSlot { id: "room-a".into(), width: 3.0, height: 3.0 },
        Wfc2dEditorCommand::ConnectSlots { id: "edge-ab".into(), from_slot_id: "room-a".into(), to_slot_id: "room-b".into(), relation: String::new() },
        Wfc2dEditorCommand::DisconnectSlots { id: "edge-a-corridor".into() },
        Wfc2dEditorCommand::PinSlot { id: "room-a".into(), tile_id: String::new() },
        Wfc2dEditorCommand::UnpinSlot { id: "room-a".into() },
        Wfc2dEditorCommand::CreateTile { id: "door".into(), label: None, weight: 1.0, shape: "diamond".into(), color: "#336699".into() },
        Wfc2dEditorCommand::DeleteTile { id: "room".into() },
        Wfc2dEditorCommand::ChangeTileWeight { tile_id: "room".into(), weight: 4.0 },
        Wfc2dEditorCommand::ChangeTileLabel { tile_id: "room".into(), label: Some("Chamber".into()) },
        Wfc2dEditorCommand::ChangeTileMedia { tile_id: "room".into(), shape: "triangle".into(), color: "#ff8800".into() },
        Wfc2dEditorCommand::ChangeRule { id: "rule-room-room".into(), tile_a_id: "room".into(), tile_b_id: "room".into(), relation: None, allowed: false },
        Wfc2dEditorCommand::ChangeEdgeRelation { id: "edge-a-corridor".into(), relation: "above".into() },
        Wfc2dEditorCommand::CreateRule { id: "rule-x".into(), tile_a_id: "room".into(), tile_b_id: "corridor".into(), relation: None, allowed: true },
        Wfc2dEditorCommand::DeleteRule { id: "rule-room-room".into() },
    ];
    for command in &commands {
        let emit = dispatch(command, &document, &config).expect("command dispatches");
        assert_eq!(emit.artifact_mutations.len(), 1, "{command:?} did not emit exactly one mutation");
        assert!(emit.config_mutations.is_empty(), "{command:?} must not touch the pane config");
    }
}

/// 🎥️ Camera and armed-tile verbs go to the PANE config, never to the document lanes.
#[test]
fn view_commands_never_touch_the_document() {
    let document = crate::examples::two_room_corridor::document();
    let config = Wfc2dConfig::default();
    for command in [Wfc2dEditorCommand::ChangeCamera { x: 1.0, y: 2.0, zoom: 3.0 }, Wfc2dEditorCommand::ChangeActiveTile { tile_id: "room".into() }] {
        let emit = dispatch(&command, &document, &config).expect("command dispatches");
        assert!(emit.artifact_mutations.is_empty(), "{command:?} must not emit a document mutation");
        assert_eq!(emit.config_mutations.len(), 1);
    }
}

/// 📌️ A pin with no armed tile and no tiles at all is refused with a domain error, never a pin to
/// an empty id the mutation would then have to reject.
#[test]
fn pinning_without_any_tile_is_refused() {
    let command = Wfc2dEditorCommand::PinSlot { id: "room-a".into(), tile_id: String::new() };
    assert!(dispatch(&command, &crate::Wfc2dSnapshot::default(), &Wfc2dConfig::default()).is_err());
}

/// 🖼️ Both windows render non-empty for every bundled example.
#[test]
fn both_windows_render_for_every_example() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let config = Wfc2dConfig::default();
    let transient = crate::editor::wfc2d::transient::Wfc2dTransient::default();
    for document in crate::examples::documents() {
        for body in [graph::WFC_GRAPH_BODY, preview::WFC_2D_PREVIEW_BODY] {
            crate::editor::wfc2d::render_body(body, &document, &config, &transient, None, None, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).expect("window renders");
        }
    }
}

/// ⚡️ Every command round-trips through its own binary op encoding.
#[test]
fn commands_round_trip_through_their_binary_codec() {
    let command = Wfc2dEditorCommand::MoveSlot { id: "room-a".into(), x: 1.5, y: -2.5 };
    let bytes = protocol::OpBinary::encode_op(&command).expect("command encodes");
    let decoded: Wfc2dEditorCommand = protocol::OpBinary::decode_op(&bytes).expect("command decodes");
    assert_eq!(decoded, command);
}

/// 🫧️ THE HOST PATH. `render_with_transient` is exactly what `ArtifactEditor::render_with_request_context`
/// runs (it is a one-line delegation), so this drives the real render entry point with a real
/// `TransientView` and proves the solved assignment reaches `wfc-2d-preview` in a running app — the
/// gap the wfc2d audit flagged as blocking. The two arguments left out (`ArtifactInstanceOperationOwnerHandle`
/// and `InteractionView`) are unconstructible from this crate — `InteractionView`'s fields are
/// `pub(crate)` in the framework crate — and neither is read by this artifact's render.
/// 🎨 …and the difference is the tile media, not an incidental label: the solved projection carries
/// one path layer per solved slot, the unsolved one carries none.
/// 🔎️ The fixture tree projection includes the surface bytes and retained child lanes that the host reads.
#[semio_framework_async_macros::async_test]
async fn the_host_render_path_paints_the_solved_assignment() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use crate::editor::wfc2d::transient::Wfc2dTransient;
    let document = crate::examples::two_room_corridor::document();
    let config = Wfc2dConfig::default();
    let history = semio_plugin::HistoryView::empty();
    let context = semio_plugin::AppRenderOperationContext { app_instance_id: 1, base_revision: semio_framework_job::RevisionId(1), generation: semio_framework_job::Generation(1), canonical_base_revision: [1;32], mounted_policy: semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT };
    let doc = semio_plugin::ArtifactView::with_render_context(&document, &history, semio_plugin::ChildContentView::EMPTY, context, "wfc2d", None).await;
    assert!(doc.operation_optional().is_none());
    let cfg = semio_plugin::ConfigView { snapshot: &config, window: None };

    let solved = Wfc2dTransient { source_revision: vec![1;32],
        cells: cells(&document, &[("corridor", "corridor"), ("room-a", "room"), ("room-b", "room")]),
        contradiction: false,
    };
    let empty = Wfc2dTransient::default();

    let painted = crate::editor::wfc2d::render_with_transient(preview::WFC_2D_PREVIEW_BODY, &doc, &cfg, &semio_plugin::TransientView { snapshot: &solved, window: None }, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).expect("the host render path renders");
    let unsolved = crate::editor::wfc2d::render_with_transient(preview::WFC_2D_PREVIEW_BODY, &doc, &cfg, &semio_plugin::TransientView { snapshot: &empty, window: None }, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).expect("the host render path renders unsolved too");
    let unsolved = project_preview_tree(unsolved);
    assert_ne!(project_preview_tree(painted), unsolved, "the transient lane never reached the preview window: a solved board rendered identically to an unsolved one");

    let changed = semio_plugin::ArtifactView::with_render_context(&document, &history, semio_plugin::ChildContentView::EMPTY, semio_plugin::AppRenderOperationContext { canonical_base_revision: [2;32], ..context }, "wfc2d", None).await;
    let stale = crate::editor::wfc2d::render_with_transient(preview::WFC_2D_PREVIEW_BODY, &changed, &cfg, &semio_plugin::TransientView { snapshot: &solved, window: None }, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).unwrap();
    assert_eq!(project_preview_tree(stale), unsolved);
    let unbound = semio_plugin::ArtifactView::new(&document, &history);
    let hidden = crate::editor::wfc2d::render_with_transient(preview::WFC_2D_PREVIEW_BODY, &unbound, &cfg, &semio_plugin::TransientView { snapshot: &solved, window: None }, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).unwrap();
    assert_eq!(project_preview_tree(hidden), unsolved);
    let solved_layers = preview::preview_layers_json(&document, &solved, None);
    let unsolved_layers = preview::preview_layers_json(&document, &empty, None);
    for slot in &document.slots {
        assert!(solved_layers.contains(&format!("tile-{}-", slot.id)), "slot {} lost its solved tile media", slot.id);
    }
    assert!(!unsolved_layers.contains("\"kind\":\"path\""), "an unsolved, unpinned board must paint no tile media");
}

/// 🖼️ A bitmap tile reaches the canvas as a real PNG data URL through the same host path.
#[test]
fn the_host_render_path_paints_bitmap_tiles_as_pixels() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use crate::editor::wfc2d::transient::Wfc2dTransient;
    let document = crate::examples::terrain_ring::document();
    let tile = document.tiles[0].id.clone();
    let transient = Wfc2dTransient { source_revision: Vec::new(), cells: cells(&document, &document.slots.iter().map(|slot| (slot.id.as_str(), tile.as_str())).collect::<Vec<_>>()), contradiction: false };
    let layers = preview::preview_layers_json(&document, &transient, None);
    assert!(layers.contains("\"kind\":\"image\""), "a bitmap tile must paint an image layer, not a labelled rect");
    assert!(layers.contains("data:image/png;base64,"), "a bitmap tile must carry a real png data url");
    assert!(!layers.contains("bitmap\",\"kind\":\"rect\""), "no bitmap tile may fall back to the outline placeholder here");

    let config = Wfc2dConfig::default();
    let history = semio_plugin::HistoryView::empty();
    let doc = semio_plugin::ArtifactView::new(&document, &history);
    let cfg = semio_plugin::ConfigView { snapshot: &config, window: None };
    crate::editor::wfc2d::render_with_transient(preview::WFC_2D_PREVIEW_BODY, &doc, &cfg, &semio_plugin::TransientView { snapshot: &transient, window: None }, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).expect("the raster board renders through the host path");
}

//#region 🕹️GraphGestures
/// 🔗️ The shared node-graph record contract (`🧰️framework/🔨️modules/🛠️tool-machine/🧫️fixtures/🧫️node-graph-edit-rows`), as JSON.
fn node_graph_rows_fixture() -> serde_json::Value {
    serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../../../../../🧰️framework/🔨️modules/🛠️tool-machine/🧪️tests/🧫️fixtures/🧫️node-graph-edit-rows/🔣️.json"))).expect("the node-graph row fixture is JSON")
}

fn graph_edit(rows: serde_json::Value) -> Result<semio_plugin::Emit<crate::Wfc2dMutation, crate::editor::wfc2d::config::Wfc2dConfigMutation>, semio_plugin::Fault> {
    dispatch(&Wfc2dEditorCommand::NodeGraphEdit { operations_json: rows.to_string() }, &crate::examples::two_room_corridor::document(), &Wfc2dConfig::default())
}

/// 🔭️ On opening, every example's graph is readable: at the zoom that fits it into the window the names are drawn at
/// their world size and no two nodes, even at the widest, overlap.
#[test]
fn every_example_opens_as_a_readable_graph() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔭️graph-scale.json")).expect("fixture");
    let pair = |value: &serde_json::Value| [value[0].as_f64().unwrap(), value[1].as_f64().unwrap()];
    let (window, node, padding) = (pair(&law["window"]), pair(&law["node"]), law["padding"].as_f64().unwrap());
    let (text, cases) = (&law["text"], law["cases"].as_array().expect("cases"));
    let documents = crate::examples::documents();
    assert_eq!(cases.len(), documents.len());
    for (case, document) in cases.iter().zip(documents) {
        let scale = crate::editor::wfc2d::wfc2d_graph_scale(&document);
        assert!((scale - case["scale"].as_f64().unwrap()).abs() < 1e-2, "{}: {scale}", case["example"]);
        let slots: Vec<[f64; 2]> = document.slots.iter().map(|slot| [slot.x, slot.y]).collect();
        for (index, a) in slots.iter().enumerate() {
            assert!(slots[index + 1..].iter().all(|b| (0..2).any(|axis| (a[axis] - b[axis]).abs() * scale >= node[axis])), "{}: nodes overlap", case["example"]);
        }
        let zoom = (0..2)
            .map(|axis| {
                let span = slots.iter().map(|slot| slot[axis]).fold(f64::MIN, f64::max) - slots.iter().map(|slot| slot[axis]).fold(f64::MAX, f64::min);
                (window[axis] - 2.0 * padding) / (span * scale + node[axis])
            })
            .fold(f64::MAX, f64::min);
        let (world, min, max) = (text["world"].as_f64().unwrap(), text["min"].as_f64().unwrap(), text["max"].as_f64().unwrap());
        assert!(zoom >= law["namesFromZoom"].as_f64().unwrap().max(min / world), "{}: zoom {zoom}", case["example"]);
        assert!((world * zoom).clamp(min, max) >= law["minLabelPx"].as_f64().unwrap());
    }
}

/// 🔗️ Against the shared contract: every accepted row decodes — `setSlider` and `insertPort` are refused BY NAME, a wfc
/// slot graph has neither inline sliders nor variadic ports — and every refused row (the deleted `setHostSnapshot` and
/// `deleteSelection` included) refuses its whole batch.
#[test]
fn node_graph_rows_follow_the_shared_contract() {
    let fixture = node_graph_rows_fixture();
    for case in fixture["accepted"].as_array().expect("accepted rows") {
        let result = graph_edit(serde_json::json!([case["row"].clone()]));
        match case["row"]["operation"].as_str() {
            Some("setSlider" | "insertPort") => assert_eq!(result.err().map(|fault| fault.code.0), Some("wfc2d.node-graph.row".into()), "{}", case["id"]),
            _ => assert!(result.is_ok(), "{}: {:?}", case["id"], result.as_ref().err()),
        }
    }
    for case in fixture["refused"].as_array().expect("refused rows") {
        let Err(fault) = graph_edit(serde_json::json!([{ "operation": "disconnect", "synapseId": "edge-a-corridor" }, case["row"].clone()])) else { panic!("{} must refuse its batch", case["id"]) };
        assert_eq!(fault.code.0, "wfc2d.node-graph.row", "{}", case["id"]);
    }
}

/// ✋️ A released drag (the `move` record) lands ONE relative `drag-slots` leaf over every moved slot, in document units;
/// an absolute move row is no record and is refused by name.
#[test]
fn a_journaled_drag_record_lands_one_relative_leaf_and_a_malformed_one_is_refused() {
    let scale = crate::editor::wfc2d::wfc2d_graph_scale(&crate::examples::two_room_corridor::document());
    let emit = graph_edit(serde_json::json!([{ "operation": "move", "gestureId": "node-drag:1", "nodeIds": ["room-a", "room-b", "ghost"], "dx": 2.0 * scale, "dy": -0.5 * scale }])).expect("a record dispatches");
    assert_eq!(emit.artifact_mutations, vec![crate::mutations::drag_slots(vec!["room-a".into(), "room-b".into()], 2.0, -0.5)], "slots only, offset in document units");
    let Err(fault) = graph_edit(serde_json::json!([{ "operation": "move", "nodeId": "room-a", "x": 1.0, "y": 2.0 }])) else { panic!("an absolute move row is no gesture record") };
    assert_eq!(fault.code.0, "wfc2d.node-graph.row");
}

/// 📐️ Two records of one batch moving nodes by DIFFERENT offsets are two leaves, still ONE edit.
#[test]
fn two_records_moving_by_different_offsets_are_one_edit_of_two_leaves() {
    let scale = crate::editor::wfc2d::wfc2d_graph_scale(&crate::examples::two_room_corridor::document());
    let emit = graph_edit(serde_json::json!([
        { "operation": "move", "gestureId": "align:1", "nodeIds": ["room-a"], "dx": 0.0, "dy": scale },
        { "operation": "move", "gestureId": "align:1", "nodeIds": ["corridor"], "dx": 0.0, "dy": 2.0 * scale }
    ]))
    .expect("an align dispatches");
    assert_eq!(emit.artifact_mutations, vec![crate::mutations::drag_slots(vec!["room-a".into()], 0.0, 1.0), crate::mutations::drag_slots(vec!["corridor".into()], 0.0, 2.0)]);
}

/// 🧾️ With command authority (an admission's seed) the gesture is ONE `ToolTransaction` of `<appId>#nodeGraphEdit`;
/// two gestures are two transactions; a gesture that moves nothing leaves zero trace.
#[test]
fn a_seeded_gesture_is_one_tool_transaction_and_nothing_moved_is_zero_trace() {
    let document = crate::examples::two_room_corridor::document();
    let scale = crate::editor::wfc2d::wfc2d_graph_scale(&crate::examples::two_room_corridor::document());
    let record = |gesture: &str, dx: f64| format!("[{{\"operation\":\"move\",\"gestureId\":\"{gesture}\",\"nodeIds\":[\"room-a\"],\"dx\":{},\"dy\":0.0}}]", dx * scale);
    let first = crate::editor::wfc2d::dispatch(&Wfc2dEditorCommand::NodeGraphEdit { operations_json: record("node-drag:1", 1.0) }, &document, &Wfc2dConfig::default(), "seed-one").expect("the drag dispatches");
    let transaction = first.transaction.clone().expect("the release is a tool transaction");
    assert!(transaction.id.starts_with("tx-") && transaction.tool == "s.wfc.wfc2d@1/*#editor#nodeGraphEdit", "{transaction:?}");
    let second = crate::editor::wfc2d::dispatch(&Wfc2dEditorCommand::NodeGraphEdit { operations_json: record("node-drag:2", 1.0) }, &document, &Wfc2dConfig::default(), "seed-two").expect("the second drag dispatches");
    assert_ne!(second.transaction.expect("second ref").id, transaction.id, "two gestures are two transactions");
    let idle = crate::editor::wfc2d::dispatch(&Wfc2dEditorCommand::NodeGraphEdit { operations_json: record("node-drag:3", 0.0) }, &document, &Wfc2dConfig::default(), "seed-three").expect("a release that moved nothing dispatches");
    assert!(idle.artifact_mutations.is_empty() && idle.transaction.is_none(), "a release that moved nothing leaves zero trace");
}

/// 🔗️ A wire drawn between two slots lands as ONE `connect-slots` with a fresh edge id; one already there leaves nothing.
#[test]
fn a_drawn_wire_lands_exactly_one_connect_slots() {
    let emit = graph_edit(serde_json::json!([{ "operation": "connect", "sourceNodeId": "room-a", "sourcePortId": "adjacent-out", "targetNodeId": "room-b", "targetPortId": "adjacent-in" }])).expect("a wire dispatches");
    assert!(matches!(emit.artifact_mutations.as_slice(), [crate::Wfc2dMutation::ConnectSlots(wire)] if wire.edge.from_slot_id == "room-a" && wire.edge.to_slot_id == "room-b"), "{:?}", emit.artifact_mutations);
    let again = graph_edit(serde_json::json!([{ "operation": "connect", "sourceNodeId": "corridor", "sourcePortId": "adjacent-out", "targetNodeId": "room-a", "targetPortId": "adjacent-in" }])).expect("a wire dispatches");
    assert!(again.artifact_mutations.is_empty(), "room-a already borders the corridor, in either direction");
}

/// ✂️ A cut wire lands as ONE `disconnect-slots` naming the document's own edge id.
#[test]
fn a_cut_wire_lands_exactly_one_disconnect_slots() {
    let emit = graph_edit(serde_json::json!([{ "operation": "disconnect", "synapseId": "edge-a-corridor" }])).expect("a cut dispatches");
    assert_eq!(emit.artifact_mutations, vec![crate::mutations::disconnect_slots("edge-a-corridor".into())]);
}

/// 🗑️ A delete row cuts the named adjacencies and deletes the named slots (each cascading its own wires), once each.
#[test]
fn a_delete_row_cuts_its_wires_and_deletes_its_slots() {
    let emit = graph_edit(serde_json::json!([{ "operation": "delete", "nodeIds": ["room-b", "ghost"], "synapseIds": ["edge-a-corridor", "edge-a-corridor-ghost"] }])).expect("a delete dispatches");
    assert_eq!(emit.artifact_mutations, vec![crate::mutations::disconnect_slots("edge-a-corridor".into()), crate::mutations::delete_slot("room-b".into())]);
}

/// 🧘 An empty batch (a host abort) is not an edit at all.
#[test]
fn an_empty_batch_is_no_edit() {
    assert!(graph_edit(serde_json::json!([])).expect("an empty batch dispatches").artifact_mutations.is_empty());
}

/// 🛂️ A verb aimed at an id the document does not hold is refused BY NAME rather than minting an edit
/// against nothing — the palette's argument defaults are static and outlive the example they were
/// authored against.
#[test]
fn a_verb_against_an_unknown_id_is_refused_by_name() {
    let document = crate::examples::two_room_corridor::document();
    for (command, code) in [
        (Wfc2dEditorCommand::DeleteSlot { id: "nope".into() }, "wfc2d.slot.unknown-slot"),
        (Wfc2dEditorCommand::UnpinSlot { id: "nope".into() }, "wfc2d.slot.unknown-slot"),
        (Wfc2dEditorCommand::DeleteTile { id: "nope".into() }, "wfc2d.tile.unknown-tile"),
        (Wfc2dEditorCommand::DisconnectSlots { id: "nope".into() }, "wfc2d.edge.unknown-edge"),
        (Wfc2dEditorCommand::DeleteRule { id: "nope".into() }, "wfc2d.rule.unknown-rule"),
        (Wfc2dEditorCommand::CreateSlot { id: "room-a".into(), x: 0.0, y: 0.0, width: 1.0, height: 1.0 }, "wfc2d.id.taken"),
    ] {
        let Err(fault) = dispatch(&command, &document, &Wfc2dConfig::default()) else { panic!("an unknown id must be refused: {command:?}") };
        assert_eq!(fault.code.0, code, "{command:?}");
    }
}

/// 🏁 The solve the preview paints is the artifact's OWN inference, run to completion.
#[test]
fn the_fill_payload_converts_a_real_transient_assignment() {
    let document = crate::examples::two_room_corridor::document();
    let commit = crate::inferences::solve_with_clock(&document, semio_framework_job::logical_now_us).expect("test-only inference oracle");
    let transient = crate::editor::wfc2d::modes::edit::tools::fill::payload_from_commit(&document, &commit).into_transient(&document);
    assert!(!transient.contradiction, "the boot example is satisfiable");
    let solved = crate::editor::wfc2d::transient::assignment_index(&transient, &document);
    assert_eq!(solved.len(), document.slots.len(), "every slot is assigned");
    for (slot, tile) in solved {
        assert!(document.tiles.iter().any(|known| known.id == tile), "slot {slot} was assigned an undeclared tile");
    }
}

/// 🗃️ Loading an example replaces the content in one mutation, so one undo step; the content already held is no edit.
#[test]
fn the_example_picker_replaces_the_content_in_one_mutation() {
    let document = crate::examples::two_room_corridor::document();
    for example_id in [crate::examples::two_room_corridor::ID, crate::examples::wall_roof_facade_strip::ID, crate::examples::hex_ring::ID, crate::examples::terrain_ring::ID] {
        let emit = dispatch(&Wfc2dEditorCommand::SetActiveExample { example_id: example_id.to_string() }, &document, &Wfc2dConfig::default()).expect("every offered example loads");
        assert!(emit.effects.is_empty(), "no load effect drops the history");
        assert_eq!(emit.artifact_mutations.len(), usize::from(example_id != crate::examples::two_room_corridor::ID));
    }
    let Err(fault) = dispatch(&Wfc2dEditorCommand::SetActiveExample { example_id: "not-an-example".into() }, &document, &Wfc2dConfig::default()) else { panic!("an unknown example must be refused") };
    assert_eq!(fault.code.0, "wfc2d.example.unknown");
}
//#endregion 🕹️GraphGestures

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
    let tools: std::collections::BTreeSet<&str> = crate::editor::wfc2d::WFC_2D_RETAINED_TOOL_IDS.iter().copied().collect();
    let publication: std::collections::BTreeSet<&str> = <Wfc2dRetainedCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS.iter().map(|contract| contract.tool_id).collect();
    assert_eq!(publication, tools, "every owned tool declares exactly one publication-lane contract");
    for contract in <Wfc2dRetainedCommandJobFactory as ArtifactOwnedToolJobFactory>::PUBLICATION_CONTRACTS {
        assert!(!contract.lanes.is_empty(), "tool {} declares no publication lane", contract.tool_id);
    }
    let proofs: std::collections::BTreeSet<&str> = <Wfc2dEditor as semio_plugin::ArtifactEditor>::bounded_first_step_tool_proofs().iter().map(|proof| proof.tool_id()).collect();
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
    let definition = create_wfc2d_editor();
    let declared: std::collections::BTreeMap<String, semio_framework::InteractiveJobClassification> = definition
        .window_kinds
        .iter()
        .flat_map(|window| semio_framework::window_kind_actions(&definition, window))
        .map(|action| (action.id.clone(), action.semantics.execution.interactive_job))
        .chain(definition.commands.iter().map(|command| (command.id.clone(), command.semantics.execution.interactive_job)))
        .collect();
    for tool_id in crate::editor::wfc2d::WFC_2D_RETAINED_TOOL_IDS {
        assert_eq!(
            declared.get(*tool_id),
            Some(&semio_framework::InteractiveJobClassification::Migrated),
            "retained tool '{tool_id}' is declared by no window kind and no app action, so the framework refuses its proof row"
        );
    }
}

/// 🎯️ LAW: the editor declares the artifact kind it edits (the artifact's own `artifact_kind()`), which is
/// what the hub's one open-target rule (`app_opens_kind`, `🌎️hub/🗿️artifact-authority/🔏️trusted-catalog/🦀️.rs`)
/// pairs with this editor and the viewer of its dialect — so a WFC 2D rule set can be created and opened as a hub document.
#[test]
fn the_editor_declares_the_artifact_kind_it_edits() {
    assert_eq!(create_wfc2d_editor().artifact_kinds, vec![crate::artifact_kind()]);
}

semio_plugin::history_edit_acceptance_law!("wfc", Wfc2dEditor, || semio_plugin::App { definition: create_wfc2d_editor(), examples: Vec::new() }, "../..");

/// 🎬️ The shared picker contract loads the boot document when its selection is cleared.
#[test]
fn the_example_picker_obeys_the_language_neutral_selection_contract() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️example-selection/🔣️.json")).expect("selection contract");
    let artifact = fixture["artifacts"].as_array().unwrap().iter().find(|row| row["id"] == "wfc2d").unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let input = case["input"].as_str().unwrap_or_else(|| artifact["examples"][case["exampleIndex"].as_u64().unwrap() as usize].as_str().unwrap());
        let actual = wfc2d_example_document(input);
        let expected = match case["select"].as_str().unwrap() {
            "default" => Some(crate::examples::two_room_corridor::document()),
            "named" => Some(crate::examples::wall_roof_facade_strip::document()),
            _ => None,
        };
        assert_eq!(actual, expected, "{}", case["id"]);
    }
    let examples = [
        (crate::examples::two_room_corridor::ID, crate::examples::two_room_corridor::document()),
        (crate::examples::wall_roof_facade_strip::ID, crate::examples::wall_roof_facade_strip::document()),
        (crate::examples::hex_ring::ID, crate::examples::hex_ring::document()),
        (crate::examples::terrain_ring::ID, crate::examples::terrain_ring::document()),
    ];
    let expected_ids: Vec<_> = examples.iter().map(|(id, _)| *id).collect();
    let fixture_ids: Vec<_> = artifact["examples"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect();
    assert_eq!(fixture_ids, expected_ids);
    for (id, expected) in examples {
        assert_eq!(wfc2d_example_document(id), Some(expected), "{id}");
    }
}

/// ⏯️ The streaming selection and render projection fence live fill payloads with both run and render identities.
#[semio_framework_async_macros::async_test]
async fn streamed_live_fill_obeys_the_portable_revision_contract() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️preview-revisions/🔣️.json")).unwrap();
    let document = crate::examples::two_room_corridor::document();
    let history = semio_plugin::HistoryView::empty();
    let config = Wfc2dConfig::default();
    let cfg = semio_plugin::ConfigView { snapshot: &config, window: None };
    let empty = crate::editor::wfc2d::transient::Wfc2dTransient::default();
    let lane = semio_plugin::TransientView { snapshot: &empty, window: None };
    for case in fixture["cases"].as_array().unwrap() {
        let source: Vec<u8> = serde_json::from_value(case["sourceRevision"].clone()).unwrap();
        let revision: Option<[u8;32]> = serde_json::from_value(case["currentRevision"].clone()).unwrap();
        let doc = match revision {
            Some(revision) => semio_plugin::ArtifactView::with_render_context(&document, &history, semio_plugin::ChildContentView::EMPTY, semio_plugin::AppRenderOperationContext { app_instance_id: 1, base_revision: semio_framework_job::RevisionId(1), generation: semio_framework_job::Generation(1), canonical_base_revision: revision, mounted_policy: semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT }, "wfc2d", None).await,
            None => semio_plugin::ArtifactView::new(&document, &history),
        };
        let baseline = crate::editor::wfc2d::render_with_transient(preview::WFC_2D_PREVIEW_BODY, &doc, &cfg, &lane, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).unwrap();
        let payload = crate::editor::wfc2d::modes::edit::tools::fill::Wfc2dFillTickPayload { source_revision: source.clone(), assignments: document.slots.iter().map(|slot| (slot.id.clone(), Some(document.tiles[0].id.clone()))).collect(), contradiction: false, done: false, trace: Vec::new(), ..Default::default() };
        let identity = semio_framework_tool_run::ToolRunIdentity::new(semio_framework_tool_run::ToolRunId { app_instance_id: 1, run: 9 }, source.try_into().unwrap_or([9;32]));
        let mut run = semio_plugin::ToolRunView::new("fill", identity, semio_framework_tool_run::ToolRunState::Running);
        run.payload = Some(semio_framework_value::factory::SharedOriginalStorage::from_cold(crate::editor::wfc2d::modes::edit::tools::fill::encode_fill_payload(&payload)));
        let mut doc = doc.with_tool_run(Some(run));
        let decoded = doc.tool_run().filter(|run| revision.is_some_and(|current| current == run.identity.base_revision)).and_then(|run| preview::select_fill_payload(&run.tool_id,run.state,&run.identity.base_revision,std::io::Cursor::new(run.payload.as_deref()?)));
        let actual = crate::editor::wfc2d::render_body_with_payload(preview::WFC_2D_PREVIEW_BODY, &document, &config, &empty, decoded, revision, &semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)).unwrap();
        retire_run(doc.take_tool_run().expect("the bound run"));
        let different = project_preview_tree(actual) != project_preview_tree(baseline);
        assert_eq!(different, case["visible"].as_bool().unwrap(), "{}", case["id"]);
    }
}

/// 🏁️ The assignments of a tick are the state of every slot it names, while the run solves and when it completes; the trace is history and changes nothing drawn.
#[test]
fn a_live_preview_shows_the_assignments_of_its_tick_and_never_its_trace() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    use crate::editor::wfc2d::modes::edit::tools::fill::{Wfc2dFillTickPayload, Wfc2dFillTraceEvent};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️completed-preview/🔣️.json")).unwrap();
    let document = crate::examples::two_room_corridor::document();
    let config = Wfc2dConfig::default();
    let revision = [7;32];
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let drawn = |payload: Wfc2dFillTickPayload| project_preview_tree(crate::editor::wfc2d::render_body_with_payload(preview::WFC_2D_PREVIEW_BODY, &document, &config, &crate::editor::wfc2d::transient::Wfc2dTransient::default(), Some(payload), Some(revision), &view).unwrap());
    for case in fixture["cases"].as_array().unwrap() {
        let tile = |field: &str| document.tiles[case[field].as_u64().unwrap() as usize].id.clone();
        let slot = document.slots[0].id.clone();
        let payload = |assigned: String, trace: Vec<Wfc2dFillTraceEvent>| Wfc2dFillTickPayload { source_revision: revision.to_vec(), assignments: [(slot.clone(), Some(assigned))].into_iter().collect(), done: case["done"].as_bool().unwrap(), trace, ..Default::default() };
        let trace = vec![Wfc2dFillTraceEvent { slot_id: slot.clone(), tile_id: tile("traced"), discarded: case["discarded"].as_bool().unwrap() }];
        let actual = drawn(payload(tile("assigned"), trace));
        assert_eq!(actual, drawn(payload(tile("assigned"), Vec::new())), "{}", case["id"]);
        assert_ne!(actual, drawn(payload(tile("traced"), Vec::new())), "{}", case["id"]);
    }
}

#[test]
fn finalized_fill_keeps_its_complete_payload_until_transient_handoff() {
    use crate::editor::wfc2d::modes::edit::tools::fill::{self, Wfc2dFillTickPayload};
    use semio_framework_tool_run::{ToolRunId, ToolRunIdentity, ToolRunState};
    let revision = [7; 32];
    for (state, done, visible) in [(ToolRunState::Finalized, true, true), (ToolRunState::Finalized, false, false), (ToolRunState::Aborted, true, false), (ToolRunState::Faulted, true, false), (ToolRunState::Aborting, false, false)] {
        let payload = Wfc2dFillTickPayload { source_revision: revision.to_vec(), done, ..Default::default() };
        let mut run = semio_plugin::ToolRunView::new("fill", ToolRunIdentity::new(ToolRunId { app_instance_id: 1, run: 1 }, revision), state);
        run.payload = Some(semio_framework_value::factory::SharedOriginalStorage::from_cold(fill::encode_fill_payload(&payload)));
        assert_eq!(preview::select_fill_payload(&run.tool_id,run.state,&run.identity.base_revision,std::io::Cursor::new(run.payload.as_deref().unwrap())).is_some(), visible, "{state:?}");
        retire_run(run);
    }
}

#[test]
fn streamed_fill_wire_matches_native_codec_and_rejects_duplicate_members() {
    use crate::editor::wfc2d::modes::edit::tools::fill::{self, Wfc2dFillTickPayload, Wfc2dFillTraceEvent};
    let payload = Wfc2dFillTickPayload { source_revision: vec![7; 32], assignments: [("a".into(), Some("tile".into())), ("b".into(), None)].into_iter().collect(), contradiction: false, done: true, trace: vec![Wfc2dFillTraceEvent { slot_id: "a".into(), tile_id: "tile".into(), discarded: false }], ..Default::default() };
    let bytes = fill::encode_fill_payload(&payload);
    assert_eq!(preview::decode_original_fill(std::io::Cursor::new(&bytes)), fill::decode_fill_payload(&bytes));
    let duplicate = br#"{"sourceRevision":[],"assignments":{"a":null,"a":null},"contradiction":false,"done":true}"#;
    assert!(preview::decode_original_fill(std::io::Cursor::new(duplicate)).is_none());
    let unknown = br#"{"sourceRevision":[],"assignments":{},"contradiction":false,"done":true,"extra":1}"#;
    assert!(preview::decode_original_fill(std::io::Cursor::new(unknown)).is_none());
}

/// 🌳️ Projects and retires the actual preview tree, including its retained children.
fn project_preview_tree(tree: semio_plugin::ComponentTree) -> String {
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).expect("the preview tree projects")
}

/// ♻️ Retires both shared original storages of a tool run so neither alias ever drops live.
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
    let mut app = semio_plugin::artifact_app_laws::new_app_with_registry::<semio_plugin::EditorApp<crate::editor::wfc2d::Wfc2dEditor>>(|| semio_plugin::App { definition: crate::editor::wfc2d::create_wfc2d_editor(), examples: Vec::new() }, semio_os_kernel::ActorId(semio_os_kernel::LOCAL_ACTOR_ID.into()), policy, &mut semio_plugin::artifact_app_laws::fixture_identity()).await;
    app.bind_instance_id(semio_plugin::artifact_app_laws::meta("local").instance_id).await;
    let view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
    let json = semio_plugin::artifact_app_laws::render_registered_fixture_app(&mut app, "wfc.wfc2d.artifact", &view, scope.cx()).await.expect("the artifact body renders");
    semio_plugin::artifact_app_laws::close_registered_fixture_app(&mut app, policy, scope.cx()).expect("the app closes");
    assert!(json.contains("\"type\":\"tree\""), "{json}");
}


fn action_args(entries: &[(&str, &str)]) -> Option<semio_framework_value::DslValue> {
    Some(semio_framework_value::DslValue::object(entries.iter().map(|(key, value)| (key.to_string(), semio_framework_value::DslValue::String(value.to_string())))))
}

fn palette_command(action: &str, entries: &[(&str, &str)]) -> Wfc2dEditorCommand {
    <Wfc2dEditor as ArtifactEditor>::command_from_action(action, &mut action_args(entries), &mut None).expect("the palette verb parses")
}

/// 🎛️ Every document verb of the palette parses its staged args and dispatches exactly one mutation.
#[test]
fn every_palette_verb_parses_and_dispatches_one_mutation() {
    let document = crate::examples::two_room_corridor::document();
    let config = Wfc2dConfig::default();
    let rows: [(&str, &[(&str, &str)]); 17] = [
        ("change-seed", &[("seed", "9")]),
        ("change-solver", &[("heuristic", "mrv"), ("maxBacktracks", "50"), ("restart", "geometric"), ("restartBase", "4"), ("restartFactor", "1.5"), ("maxAttempts", "3")]),
        ("create-slot", &[("id", "room-c"), ("x", "6"), ("y", "0"), ("width", "2"), ("height", "2")]),
        ("move-slot", &[("id", "room-a"), ("x", "1"), ("y", "1")]),
        ("create-tile", &[("id", "door"), ("label", "Door"), ("weight", "2"), ("shape", "diamond"), ("color", "#336699")]),
        ("change-tile-weight", &[("tileId", "room"), ("weight", "4")]),
        ("change-tile-label", &[("tileId", "room"), ("label", "Chamber")]),
        ("change-tile-media", &[("tileId", "room"), ("shape", "triangle"), ("color", "#ff8800")]),
        ("create-rule", &[("id", "rule-x"), ("tileAId", "room"), ("tileBId", "corridor"), ("allowed", "true")]),
        ("change-rule", &[("id", "rule-room-room"), ("tileAId", "room"), ("tileBId", "room"), ("relation", "above"), ("allowed", "true")]),
        ("change-edge-relation", &[("id", "edge-a-corridor"), ("relation", "above")]),
        ("delete-rule", &[("id", "rule-room-room")]),
        ("delete-tile", &[("id", "room")]),
        ("disconnect-slots", &[("id", "edge-a-corridor")]),
        ("pin-slot", &[("id", "room-a"), ("tileId", "room")]),
        ("unpin-slot", &[("id", "room-a")]),
        ("delete-slot", &[("id", "room-b")]),
    ];
    for (action, entries) in rows {
        let emit = dispatch(&palette_command(action, entries), &document, &config).unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
        assert_eq!(emit.artifact_mutations.len(), 1, "{action}");
    }
}

/// 🖼️ Authoring a look carries the shape and colour into the mutation instead of resetting to empty.
#[test]
fn change_tile_media_carries_the_authored_look() {
    let document = crate::examples::two_room_corridor::document();
    for (shape, color) in [("square", "#336699"), ("diamond", "336699"), ("triangle", "#33669980"), ("bitmap", "#336699")] {
        let emit = dispatch(&palette_command("change-tile-media", &[("tileId", "room"), ("shape", shape), ("color", color)]), &document, &Wfc2dConfig::default()).expect("a look dispatches");
        let Some(Wfc2dMutation::ChangeTileMedia(change)) = emit.artifact_mutations.first() else { panic!("one change-tile-media") };
        assert_ne!(change.media, crate::schema::snapshot::Wfc2dTileMedia::default(), "{shape} must paint something");
    }
    let cleared = dispatch(&palette_command("change-tile-media", &[("tileId", "room"), ("shape", "empty")]), &document, &Wfc2dConfig::default()).expect("a clear dispatches");
    let Some(Wfc2dMutation::ChangeTileMedia(change)) = cleared.artifact_mutations.first() else { panic!("one change-tile-media") };
    assert_eq!(change.media, crate::schema::snapshot::Wfc2dTileMedia::default());
    for (shape, color) in [("sphere", "#336699"), ("square", "blue"), ("square", "#12345")] {
        let Err(fault) = dispatch(&palette_command("change-tile-media", &[("tileId", "room"), ("shape", shape), ("color", color)]), &document, &Wfc2dConfig::default()) else { panic!("{shape} {color} must be refused") };
        assert_eq!(fault.code.0, "wfc2d.media.invalid");
    }
}

/// 🎯️ A verb that leaves its entity blank acts on the selected tree row or canvas slots; an explicit id wins.
#[test]
fn blank_ids_take_the_selected_rows() {
    let document = crate::examples::two_room_corridor::document();
    let config = Wfc2dConfig::default();
    let emit = crate::editor::wfc2d::dispatch_selected(&palette_command("delete-tile", &[]), &document, &config, "", &["room-a".into(), "tile:room".into()], &Default::default(), None, None).expect("the selected tile is deleted");
    assert!(matches!(emit.artifact_mutations.first(), Some(Wfc2dMutation::DeleteTile(op)) if op.id == "room"));
    let emit = crate::editor::wfc2d::dispatch_selected(&palette_command("connect-slots", &[]), &document, &config, "", &["room-a".into(), "room-b".into()], &Default::default(), None, None).expect("two canvas slots are joined");
    let Some(Wfc2dMutation::ConnectSlots(wire)) = emit.artifact_mutations.first() else { panic!("one connect-slots") };
    assert_eq!((wire.edge.from_slot_id.as_str(), wire.edge.to_slot_id.as_str(), wire.edge.id.as_str()), ("room-a", "room-b", "room-a-room-b"));
    let emit = crate::editor::wfc2d::dispatch_selected(&palette_command("delete-tile", &[("id", "corridor")]), &document, &config, "", &["tile:room".into()], &Default::default(), None, None).expect("an explicit id wins");
    assert!(matches!(emit.artifact_mutations.first(), Some(Wfc2dMutation::DeleteTile(op)) if op.id == "corridor"));
    assert!(crate::editor::wfc2d::dispatch_selected(&palette_command("delete-tile", &[]), &document, &config, "", &[], &Default::default(), None, None).is_err(), "nothing selected names nothing");
}

/// 🔁️ Clearing the example picker names no example and restores the initial one.
#[test]
fn a_cleared_example_picker_restores_the_initial_example() {
    let command = <Wfc2dEditor as ArtifactEditor>::command_from_action("setActiveExample", &mut None, &mut None).expect("a cleared picker parses");
    assert_eq!(command, Wfc2dEditorCommand::SetActiveExample { example_id: String::new() });
    let emit = dispatch(&command, &crate::examples::hex_ring::document(), &Wfc2dConfig::default()).expect("the initial example loads");
    assert!(matches!(emit.artifact_mutations.as_slice(), [Wfc2dMutation::ReplaceContent(_)]));
    let manifest = create_wfc2d_editor();
    let command = manifest.commands.iter().find(|command| command.id == "setActiveExample").expect("the picker command");
    assert!(command.args.iter().all(|arg| !arg.required), "the picker needs no example");
}

/// 📢️ Every fault code this editor raises carries a localized notice in both languages.
#[test]
fn every_fault_code_has_an_english_and_german_notice() {
    let codes = ["wfc2d.tile.unknown-tile", "wfc2d.slot.unknown-slot", "wfc2d.rule.unknown-rule", "wfc2d.edge.unknown-edge", "wfc2d.id.taken", "wfc2d.example.unknown", "wfc2d.retained.extent", "wfc2d.retained.route", "wfc2d.solver.invalid", "wfc2d.media.invalid", "wfc2d.node-graph.row", "wfc2d.action.unknown", "wfc2d.fill.args", "wfc2d.fill.payload", "wfc2d.selection.no-slot", "wfc2d.pin.tile-excluded", "wfc2d.restrict.no-tile", "wfc2d.keep.nothing-shown", "wfc2d.keep.stale"];
    let notices = <Wfc2dEditor as ArtifactEditor>::fault_notices();
    for code in codes {
        assert!(notices.iter().any(|(id, _)| *id == code), "{code} has no notice");
    }
}

/// 🖼️ The language-agnostic authoring fixture (also checked by the independent Python oracle in the ticket) names what each shape and colour paint.
#[test]
fn authored_looks_match_the_language_neutral_fixture() {
    use crate::schema::snapshot::Wfc2dTileMedia;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../🧪️tests/🧫️wfc2d-authoring-media/🔣️.json")).expect("authoring fixture");
    let document = crate::examples::two_room_corridor::document();
    let look = |shape: &str, color: &str| dispatch(&palette_command("change-tile-media", &[("tileId", "room"), ("shape", shape), ("color", color)]), &document, &Wfc2dConfig::default());
    for case in fixture["accepted"].as_array().unwrap() {
        let emit = look(case["shape"].as_str().unwrap(), case["color"].as_str().unwrap()).unwrap_or_else(|fault| panic!("{}: {fault:?}", case["id"]));
        let Some(Wfc2dMutation::ChangeTileMedia(change)) = emit.artifact_mutations.first() else { panic!("{}: one change-tile-media", case["id"]) };
        let fill: Vec<u32> = case["fill"].as_array().map(|fill| fill.iter().map(|channel| channel.as_u64().unwrap() as u32).collect()).unwrap_or_default();
        match (&change.media, case["kind"].as_str().unwrap()) {
            (Wfc2dTileMedia::Empty, "Empty") => {}
            (Wfc2dTileMedia::Vector(vector), "Vector") => {
                let path = &vector.paths[0];
                let color = path.fill.expect("a vector look is filled");
                assert_eq!(vec![color.r, color.g, color.b, color.a], fill, "{}", case["id"]);
                assert_eq!(path.segments.len() as u64, case["segments"].as_u64().unwrap(), "{}", case["id"]);
            }
            (Wfc2dTileMedia::Bitmap(bitmap), "Bitmap") => {
                let color = bitmap.palette[0];
                assert_eq!(vec![color.r, color.g, color.b, color.a], fill, "{}", case["id"]);
            }
            (other, kind) => panic!("{}: expected {kind}, painted {other:?}", case["id"]),
        }
    }
    for case in fixture["refused"].as_array().unwrap() {
        let Err(fault) = look(case["shape"].as_str().unwrap(), case["color"].as_str().unwrap()) else { panic!("{} must be refused", case["id"]) };
        assert_eq!(fault.code.0, "wfc2d.media.invalid", "{}", case["id"]);
    }
}

/// 📢️ The published notice table keeps every framework rule, so the component's `describe` never refuses it.
#[test]
fn the_fault_notice_table_is_publishable() {
    let table = semio_framework::fault_notice_definitions(<Wfc2dEditor as semio_plugin::ArtifactEditor>::fault_notices());
    assert_eq!(semio_framework::validate_fault_notices(&table), []);
}

/// 🪪️ The component's own registration of this editor accepts its notices and every tool's cancellation proof, so `describe` never refuses it.
#[test]
fn the_editor_registers_like_the_component_does() {
    let _registration = semio_plugin::plugin_app_close_prelude::editor_registration::<crate::editor::wfc2d::Wfc2dEditor>(crate::editor::wfc2d::create_wfc2d_editor());
}

#[test]
fn solve_starts_the_fill_run_on_the_dispatching_window() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/▶️solve-window.json")).expect("fixture");
    let document = crate::examples::two_room_corridor::document();
    for case in fixture["cases"].as_array().expect("cases") {
        let mut view = semio_plugin::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native);
        view.window_id = case["windowId"].as_str().map(Into::into);
        view.focused_window_id = case["focusedWindowId"].as_str().map(Into::into);
        view.window_instances = case["previews"].as_array().into_iter().flatten().filter_map(|id| Some(semio_plugin::ViewWindowInstance { id: id.as_str()?.into(), window_kind_id: crate::editor::wfc2d::modes::edit::windows::preview::WFC_2D_PREVIEW_WINDOW.into() })).collect();
        let window = crate::editor::wfc2d::wfc2d_run_window(Some(&view));
        assert_eq!(window, case["expected"].as_str(), "{case}");
        let emit = crate::editor::wfc2d::dispatch_selected(&Wfc2dEditorCommand::Solve, &document, &Wfc2dConfig::default(), "", &[], &Default::default(), window, None).expect("solve dispatches");
        let args = emit
            .effects
            .iter()
            .find_map(|effect| match effect {
                Effect::DispatchAction { action, args, .. } if action == semio_framework_tool_run::TOOL_RUN_START_ACTION_ID => args.as_ref(),
                _ => None,
            })
            .expect("solve starts a tool run");
        let semio_framework_value::DslValue::Object(entries) = args else { panic!("the run arguments are an object") };
        let stated = |key: &str| entries.iter().find_map(|(name, value)| match value {
            semio_framework_value::DslValue::String(value) if name == key => Some(value.as_str()),
            _ => None,
        });
        assert_eq!(stated(semio_framework_tool_run::TOOL_RUN_ARG_TOOL_ID), Some("fill"), "{case}");
        assert_eq!(stated(semio_framework_tool_run::TOOL_RUN_ARG_WINDOW_ID), case["expected"].as_str(), "{case}");
    }
}

/// 🚪️ Closing a document releases what its instance remembered, and only that instance's.
#[test]
fn closing_an_instance_releases_its_solve_memory() {
    use crate::editor::wfc2d::modes::edit::tools::fill::Wfc2dSolveSession;
    type Editor = crate::editor::wfc2d::Wfc2dEditor;
    let (closing, open) = (u32::MAX - 1, u32::MAX - 2);
    for instance in [closing, open] {
        Wfc2dSolveSession::set_scope(instance, Some(vec!["a".into()]));
    }
    assert!(!<Editor as semio_plugin::ArtifactEditor>::mounted_jobs_terminal_is_empty(closing));
    let demand = <Editor as semio_plugin::ArtifactEditor>::mounted_job_close_demands(closing, 4096).expect("demands");
    let grant = semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_depth: demand.depth, ..Default::default() };
    let operation = semio_framework_job::Operation::new(semio_framework_job::allocate_operation_id(), semio_framework_job::RevisionId(0), semio_framework_job::Generation(1), 0);
    let mut preview_sequence = operation.preview_sequence;
    let mut spent = semio_framework_job::RetainedCloneProgress::default();
    let mut context = semio_framework_job::StepContext::new(operation.operation, operation.generation, semio_framework_job::StepBudget::new(1, 20, grant), semio_framework_job::root_cancel_token(), || Some(0), &mut preview_sequence, &mut spent);
    let step = <Editor as semio_plugin::ArtifactEditor>::mounted_job_close_step(closing, &mut context, grant).expect("close step");
    assert!(matches!(step, semio_plugin::PluginLifecycleStep::Complete(progress) if progress.copied_items == 1));
    assert!(<Editor as semio_plugin::ArtifactEditor>::mounted_jobs_terminal_is_empty(closing));
    assert_eq!(Wfc2dSolveSession::scope(closing), None);
    assert!(!<Editor as semio_plugin::ArtifactEditor>::mounted_jobs_terminal_is_empty(open));
    Wfc2dSolveSession::release(open);
}

#[path = "../🎞️live-run/🦀️.rs"]
mod live_run;

/// 🧳️ The scene of a large board survives its pack codec and lanes without a mounted editor, and every record id plus its domain prefix is a selection target.
#[test]
fn a_large_boards_scene_decodes_and_names_its_selection_targets() {
    use crate::editor::wfc2d::modes::edit::windows::graph::{render, GraphCamera};
    use crate::editor::wfc2d::panels::artifact::interaction_topology;
    use crate::editor::wfc2d::{wfc2d_graph_overlay, Wfc2dGraphView};
    use crate::schema::snapshot::{Wfc2dSlot, Wfc2dSlotEdge, WFC_2D_DEFAULT_RELATION};

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🎯️graph-targets.json")).unwrap();
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
    let count = fixture["board"]["slots"].as_u64().unwrap() as usize;
    let columns = fixture["board"]["columns"].as_u64().unwrap() as usize;
    let id = |index: usize| format!("s{index:03}");
    let mut document = crate::examples::two_room_corridor::document();
    document.slots = (0..count).map(|index| Wfc2dSlot { id: id(index), x: (index % columns) as f64 * 3.0, y: (index / columns) as f64 * 3.0, width: 2.0, height: 2.0, pinned_tile_id: None, allowed_tile_ids: Vec::new() }).collect();
    document.edges = (1..count).map(|index| Wfc2dSlotEdge { id: format!("e{index:03}"), from_slot_id: id(index - 1), to_slot_id: id(index), relation: WFC_2D_DEFAULT_RELATION.into() }).collect();
    let selection: Vec<String> = fixture["selection"].as_array().unwrap().iter().map(text).collect();
    let view = crate::editor::wfc2d::collapse_view::collapse_view(&document, &Default::default(), None);
    let overlay = wfc2d_graph_overlay(&document, &view, &selection, semio_ui_locale::Locale::En);

    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let tree = render(&Wfc2dGraphView(&document), GraphCamera::default(), "slot", &overlay, semio_ui_locale::Locale::En).expect("the graph window renders");
    let body = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).expect("projected tree");
    let scene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes::<semio_plugin::NodeGraphScene>(&body).expect("the scene decodes");

    let domain = scene.interaction_domain.expect("an interaction domain");
    let found = [&domain.id, &domain.node_target_prefix, &domain.edge_target_prefix, &domain.handle_target_prefix];
    assert_eq!(found.map(String::as_str), ["id", "nodeTargetPrefix", "edgeTargetPrefix", "handleTargetPrefix"].map(|key| fixture["domain"][key].as_str().unwrap()));
    assert_eq!((scene.nodes.len(), scene.edges.len()), (count, count - 1));
    assert_eq!(scene.selection, selection);
    let topology = interaction_topology(&document);
    let targets: std::collections::BTreeSet<&str> = topology.domains[&domain.id].ordered.iter().map(|node| node.id.as_str()).collect();
    let named: std::collections::BTreeSet<String> = scene.nodes.iter().map(|node| format!("{}{}", domain.node_target_prefix, node.id)).chain(scene.edges.iter().map(|edge| format!("{}{}", domain.edge_target_prefix, edge.id))).collect();
    assert!(named.iter().all(|target| targets.contains(target.as_str())), "a record id names no target");
    assert!(fixture["targets"].as_array().unwrap().iter().all(|target| named.contains(target.as_str().unwrap())));
}

/// 🔲️ A dragged rectangle picks every slot it touches, in document order, from whichever corner it starts.
#[test]
fn a_dragged_rectangle_picks_the_slots_it_touches() {
    use crate::editor::wfc2d::modes::edit::windows::preview::{preview_fit, preview_pick_rect};
    use crate::schema::snapshot::Wfc2dSlot;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔲️rectangle.json")).unwrap();
    let number = |value: &serde_json::Value| value.as_f64().unwrap();
    let mut document = crate::examples::two_room_corridor::document();
    document.edges = Vec::new();
    document.slots = fixture["slots"].as_array().unwrap().iter().map(|slot| Wfc2dSlot { id: slot["id"].as_str().unwrap().into(), x: number(&slot["x"]), y: number(&slot["y"]), width: number(&slot["width"]), height: number(&slot["height"]), pinned_tile_id: None, allowed_tile_ids: Vec::new() }).collect();
    let fit = preview_fit(&document);
    for case in fixture["cases"].as_array().unwrap() {
        let corner = |key: &str| [fit.x(number(&case[key][0])), fit.y(number(&case[key][1]))];
        let expected: Vec<&str> = case["picked"].as_array().unwrap().iter().map(|id| id.as_str().unwrap()).collect();
        assert_eq!(preview_pick_rect(&document, corner("from"), corner("to")), expected, "{case}");
    }
}

/// ⏳️ A request while a cancelled run is still closing is answered with a notice, which both languages word; every other state takes it.
#[test]
fn a_request_while_a_cancelled_run_closes_is_refused_with_a_notice() {
    use crate::editor::wfc2d::{wfc2d_closing_refusal, Wfc2dEditor, Wfc2dEditorCommand};
    use semio_framework_tool_run::ToolRunState;

    for command in [Wfc2dEditorCommand::Solve, Wfc2dEditorCommand::CollapseSelectedSlots { ids: Vec::new() }] {
        let refused = wfc2d_closing_refusal(&command, Some(ToolRunState::Aborting)).err().expect("a notice");
        assert!(format!("{refused:?}").contains("wfc2d.solve.closing"), "{refused:?}");
        for run in [None, Some(ToolRunState::Running), Some(ToolRunState::Paused), Some(ToolRunState::Aborted), Some(ToolRunState::Finalized)] {
            assert!(wfc2d_closing_refusal(&command, run).is_ok(), "{run:?}");
        }
    }
    assert!(<Wfc2dEditor as semio_plugin::ArtifactEditor>::fault_notices().iter().any(|(code, _)| *code == "wfc2d.solve.closing"), "the shell has words for the refusal");
}

/// 📏️ The largest file the picker hands over and a full part of a solve fit the wire of their command; one byte more of file is refused before any command is built.
#[test]
fn the_largest_file_and_solve_fit_their_command_wire() {
    use crate::editor::wfc2d::{wfc2d_command_wire_maximum, Wfc2dEditorCommand, Wfc2dEditor};
    let file = <Wfc2dEditor as semio_plugin::ArtifactEditor>::import_maximum_bytes("importMediaFile");
    let part = semio_framework_tool_run::TOOL_RUN_TICK_BYTES_MAX / 4;
    let commands = [
        Wfc2dEditorCommand::ImportMediaFile { name: "\u{1d538}".repeat(255), payload: "a".repeat(file) },
        Wfc2dEditorCommand::CommitFill { payload_json: "a".repeat(part + 4096) },
    ];
    for command in commands {
        let wire = protocol::OpBinary::encode_op(&command).expect("the command encodes").len();
        assert!(wire > semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM && wire <= wfc2d_command_wire_maximum(&command), "{wire}");
    }
    let mut staging = semio_framework::kernel::ImportStaging::default();
    let refusal = semio_framework::kernel::import_payload_chunks(&"a".repeat(file + 1))
        .iter()
        .find_map(|chunk| staging.admit_args(Some(&semio_framework::kernel::import_chunk_arguments("large.json", chunk, None)), file).err())
        .expect("one byte more is refused");
    assert_eq!(refusal.code(), "file-import.size");
}
