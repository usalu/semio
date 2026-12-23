//! 🕸️ Laws of the generation2d `nodeGraphEdit` verb (design §5, §13.1, §13.3): wires round-trip as one-shot structural
//! edits, a released node drag and a dropped node are ONE tool transaction of the RELATIVE `move-nodes` leaf, a slider
//! press is ONE tool transaction of the ABSOLUTE `change-slider-value` leaf with provisional ticks and a zero-trace
//! cancel, and every gesture row is labelled from its leaf in English and German.

use semio_s_artifact_procedural_2d_node_graph_edit::*;
use semio_s_artifact_procedural_2d_mutations::Generation2dMutation;
use crate::app_fixture::{app, close, dispatch, snapshot_read, Generation2dApp};
use semio_s_artifact_procedural_2d_editor::Generation2dCommand;
use semio_framework::kernel::{HistoryEntry, UiDirtyScope};
use semio_framework_artifact_flow_flow::FlowHostSnapshot;
use semio_plugin::artifact_app_laws::{meta, settle_registered_typed_operation};
use semio_plugin::PluginApp;

async fn edit(app: &mut Generation2dApp, operations: serde_json::Value) {
    dispatch(app, Generation2dCommand::NodeGraphEdit(NodeGraphEdit { operations_json: operations.to_string() })).await;
}

/// 🕹️ One `nodeGraphEdit` exactly as a host sends it (`operations` plus a press's top-level `gesture`/`commit`/`abort`),
/// settled through the registered ladder.
async fn send(app: &mut Generation2dApp, args: serde_json::Value) {
    let action_meta = meta("local");
    let args: semio_framework_value::DslValue = args.into();
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "nodeGraphEdit", Some(args.clone()), &action_meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("nodeGraphEdit admitted");
    settle_registered_typed_operation(&mut app.0, action_meta.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("nodeGraphEdit settles");
}

/// 🧾️ Every applied history row that carries document operations, oldest first.
async fn edit_rows(app: &mut Generation2dApp) -> Vec<HistoryEntry> {
    let mut rows: Vec<HistoryEntry> = PluginApp::history_snapshot(&mut app.0).await.expect("history").upserts.into_iter().filter(|entry| entry.applied && !entry.op_lines.is_empty()).collect();
    rows.sort_by_key(|entry| entry.seq);
    rows
}

/// 📍️ Lays every widget of the document out on the canvas (the `reorganize` verb, ONE setup edit), so a drag has base
/// positions; answers the placed ids with their base positions.
async fn place_every_widget(app: &mut Generation2dApp) -> Vec<(String, (f64, f64))> {
    dispatch(app, Generation2dCommand::Reorganize(semio_s_artifact_procedural_2d_editor_commands::reorganize::Reorganize {})).await;
    let read = snapshot_read(app);
    read.host_snapshot.widgets.iter().map(|widget| semio_s_artifact_procedural_2d_model::widget_id(widget).to_string()).filter_map(|id| read.host_snapshot.layout.get(id.as_str()).map(|layout| (layout.x, layout.y)).map(|base| (id, base))).collect()
}

/// 📐️ Whether `id` sits at `(x, y)` up to the rounding of a relative offset re-derived from an absolute drop.
fn sits_at(app: &Generation2dApp, id: &str, (x, y): (f64, f64)) -> bool {
    position(app, id).is_some_and(|(at_x, at_y)| (at_x - x).abs() < 1e-9 && (at_y - y).abs() < 1e-9)
}

/// 🔌️ One live wire of the current document: `(id, fromNode, fromPort, toNode, toPort)`.
fn one_live_wire(host_snapshot: &FlowHostSnapshot) -> (String, String, String, String, String) {
    let synapse = host_snapshot.synapses.first().expect("every bundled example wires at least one synapse");
    (synapse.id.clone(), synapse.from.clone(), synapse.from_port.clone(), synapse.to.clone(), synapse.to_port.clone())
}

fn wire_exists(host_snapshot: &FlowHostSnapshot, from: &str, from_port: &str, to: &str, to_port: &str) -> bool {
    host_snapshot.synapses.iter().any(|synapse| synapse.from == from && synapse.from_port == from_port && synapse.to == to && synapse.to_port == to_port)
}

fn slider_value(host_snapshot: &FlowHostSnapshot, widget_id: &str) -> Option<f64> {
    host_snapshot.widgets.iter().find_map(|widget| match widget {
        semio_framework_artifact_flow_flow::Widget::InputSlider { id, value, .. } if id == widget_id => Some(*value),
        _ => None,
    })
}

fn position(app: &Generation2dApp, id: &str) -> Option<(f64, f64)> {
    snapshot_read(app).host_snapshot.layout.get(id).map(|layout| (layout.x, layout.y))
}

fn english(entry: &HistoryEntry) -> String {
    entry.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).to_string()
}

fn german(entry: &HistoryEntry) -> String {
    entry.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De).to_string()
}

/// ⚖️ LAW: `disconnect` cuts a wire and `connect` draws it again between the same two ports — the demo's neurons declare
/// their input ports, so the bare host resolves the endpoints with no operator installed.
#[semio_framework_async_macros::async_test]
async fn disconnect_then_connect_round_trips_one_wire() {
    let mut app = app().await;
    let (before, synapse_id, from, from_port, to, to_port) = {
        let read = snapshot_read(&app);
        let (id, from, from_port, to, to_port) = one_live_wire(&read.host_snapshot);
        (read.host_snapshot.synapses.len(), id, from, from_port, to, to_port)
    };
    edit(&mut app, serde_json::json!([{ "operation": "disconnect", "synapseId": synapse_id }])).await;
    {
        let read = snapshot_read(&app);
        assert_eq!(read.host_snapshot.synapses.len(), before - 1, "disconnect must remove exactly the one wire it names");
        assert!(!wire_exists(&read.host_snapshot, &from, &from_port, &to, &to_port), "the cut wire must be gone: {synapse_id}");
    }
    edit(&mut app, serde_json::json!([{ "operation": "connect", "sourceNodeId": from, "sourcePortId": from_port, "targetNodeId": to, "targetPortId": to_port }])).await;
    {
        let read = snapshot_read(&app);
        assert_eq!(read.host_snapshot.synapses.len(), before, "connect must restore exactly one wire");
        assert!(wire_exists(&read.host_snapshot, &from, &from_port, &to, &to_port), "connect must re-wire {from}:{from_port} -> {to}:{to_port}");
    }
    close(app);
}

//#region ✋️NodeDrag
/// ⚖️ LAW: a released node drag (the node-graph gesture record) is ONE edit, one row stamped with its transaction, whose
/// op is the relative `move-nodes` leaf; the dragged widget lands at its base position plus the offset.
#[semio_framework_async_macros::async_test]
async fn a_node_drag_record_is_one_transaction_of_one_relative_move() {
    let mut app = app().await;
    let (id, (x, y)) = place_every_widget(&mut app).await.remove(0);
    let ids = [id];
    let before = edit_rows(&mut app).await.len();
    edit(&mut app, serde_json::json!([{ "operation": "move", "gestureId": "node-drag:1", "nodeIds": [ids[0]], "dx": 40.0, "dy": -12.5 }])).await;
    assert_eq!(position(&app, &ids[0]), Some((x + 40.0, y - 12.5)));
    let rows = edit_rows(&mut app).await;
    let rows = &rows[before..];
    assert_eq!(rows.len(), 1, "one drag, one row: {rows:?}");
    let transaction = rows[0].transaction.as_ref().expect("the row is keyed by its tool transaction");
    assert!(transaction.id.starts_with("tx-") && transaction.tool == "s.procedural.generation2d@1/*#editor#nodeGraphEdit", "{transaction:?}");
    assert!(rows[0].op_lines.iter().all(|line| line.starts_with("move-nodes")), "{:?}", rows[0].op_lines);
    assert_eq!(english(&rows[0]), "Move 1 node(s) by (40, -12.5)");
    assert_eq!(german(&rows[0]), "1 Knoten um (40; -12,5) verschieben");
    close(app);
}

/// ⚖️ LAW: a drag that moves nothing leaves zero trace; two drags are two transactions; a palette drop
/// (`moveMediaNode`) is the same relative leaf from the widget's base position.
#[semio_framework_async_macros::async_test]
async fn zero_trace_two_transactions_and_the_palette_drop() {
    let mut app = app().await;
    let (id, (x, y)) = place_every_widget(&mut app).await.remove(0);
    let ids = [id];
    let before = edit_rows(&mut app).await.len();
    edit(&mut app, serde_json::json!([{ "operation": "move", "gestureId": "node-drag:0", "nodeIds": [ids[0]], "dx": 0.0, "dy": 0.0 }])).await;
    edit(&mut app, serde_json::json!([{ "operation": "move", "gestureId": "node-drag:0", "nodeIds": ["ghost"], "dx": 10.0, "dy": 0.0 }])).await;
    assert_eq!(edit_rows(&mut app).await.len(), before, "nothing moved, nothing recorded");
    edit(&mut app, serde_json::json!([{ "operation": "move", "gestureId": "node-drag:1", "nodeIds": [ids[0]], "dx": 10.0, "dy": 0.0 }])).await;
    dispatch(&mut app, Generation2dCommand::MoveMediaNode(semio_s_artifact_procedural_2d_editor_commands::move_media_node::MoveMediaNode { node_id: ids[0].clone(), x: x + 30.0, y: y + 30.0 })).await;
    let rows = edit_rows(&mut app).await;
    let rows = &rows[before..];
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_ne!(rows[0].transaction.as_ref().expect("first").id, rows[1].transaction.as_ref().expect("second").id, "two moves are two transactions");
    assert_eq!(rows[1].transaction.as_ref().expect("drop").tool, "s.procedural.generation2d@1/*#editor#moveMediaNode");
    assert_eq!(english(&rows[1]), "Move 1 node(s) by (20, 30)", "the drop is the offset from the base position after the first drag");
    assert!(sits_at(&app, &ids[0], (x + 30.0, y + 30.0)), "{:?}", position(&app, &ids[0]));
    close(app);
}
//#endregion ✋️NodeDrag

//#region 🎚️SliderPress
/// ⚖️ LAW: a slider press keeps its ticks provisional (the committed value moves only at the release) and lands as ONE
/// edit with ONE transaction of the absolute leaf; a second press is a second transaction; a cancelled press leaves zero
/// trace.
#[semio_framework_async_macros::async_test]
async fn a_slider_press_is_one_transaction_and_a_cancel_is_zero_trace() {
    let mut app = app().await;
    let base = slider_value(&snapshot_read(&app).host_snapshot, "slider").expect("the demo slider");
    let before = edit_rows(&mut app).await.len();
    for (value, commit) in [(5.0, false), (6.0, false), (7.5, true)] {
        send(&mut app, serde_json::json!({ "operations": [{ "operation": "setSlider", "widgetId": "slider", "value": value }], "gesture": "press-1", "commit": commit })).await;
        assert_eq!(slider_value(&snapshot_read(&app).host_snapshot, "slider"), Some(if commit { value } else { base }), "a tick stays provisional");
    }
    send(&mut app, serde_json::json!({ "operations": [{ "operation": "setSlider", "widgetId": "slider", "value": 2.0 }], "gesture": "press-2", "commit": true })).await;
    send(&mut app, serde_json::json!({ "operations": [{ "operation": "setSlider", "widgetId": "slider", "value": 9.0 }], "gesture": "press-3", "commit": false })).await;
    send(&mut app, serde_json::json!({ "operations": [], "gesture": "press-3", "abort": "blur" })).await;
    assert_eq!(slider_value(&snapshot_read(&app).host_snapshot, "slider"), Some(2.0), "the cancelled press left no value");
    let rows = edit_rows(&mut app).await;
    let rows = &rows[before..];
    assert_eq!(rows.len(), 2, "two released presses, two rows: {rows:?}");
    assert!(rows.iter().all(|entry| entry.op_lines.iter().all(|line| line.starts_with("change-slider-value"))), "{rows:?}");
    let transactions: std::collections::BTreeSet<&str> = rows.iter().map(|entry| entry.transaction.as_ref().expect("every press is a transaction").id.as_str()).collect();
    assert_eq!(transactions.len(), 2);
    assert_eq!(english(&rows[0]), "Set slider \"slider\" to 7.5");
    assert_eq!(german(&rows[0]), "Schieberegler \"slider\" auf 7,5 setzen");
    close(app);
}

/// ⚖️ LAW: a live slider tick declares the narrow refresh scope.
#[test]
fn a_slider_tick_declares_the_narrow_scope() {
    match slider_gesture_ui_scope() {
        UiDirtyScope::Partial { utilities, tools, engagements, measures, labels, .. } => {
            assert_eq!((utilities, tools, engagements, measures, labels), (false, false, false, false, false));
        }
        other => panic!("a slider tick must declare a partial scope, got {other:?}"),
    }
}
//#endregion 🎚️SliderPress

//#region 🔗️EditRows
const NODE_GRAPH_EDIT_ROWS_JSON: &str = include_str!("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🛠️tool-machine/🧪️tests/🧫️fixtures/🧫️node-graph-edit-rows/🔣️.json");

/// ⚖️ LAW (shared row contract, design §13.3; fixture `🧫️node-graph-edit-rows`): every accepted renderer row decodes, and
/// every refused one — a whole fixture (`setHostSnapshot`), an ambient-selection delete, an absolute move, an unknown
/// operation — refuses the whole `nodeGraphEdit` batch, both at admission and at authoring.
#[test]
fn node_graph_edit_takes_exactly_the_shared_row_vocabulary() {
    let fixture: serde_json::Value = serde_json::from_str(NODE_GRAPH_EDIT_ROWS_JSON).expect("node-graph edit rows fixture");
    for case in fixture["accepted"].as_array().expect("accepted rows") {
        assert!(rows(&NodeGraphEdit { operations_json: serde_json::json!([case["row"]]).to_string() }).is_ok(), "{} decodes", case["id"]);
    }
    for case in fixture["refused"].as_array().expect("refused rows") {
        let batch = serde_json::json!([{ "operation": "disconnect", "synapseId": "s1" }, case["row"]]);
        assert!(rows(&NodeGraphEdit { operations_json: batch.to_string() }).is_err(), "{} refuses the whole batch", case["id"]);
        let args: semio_framework_value::DslValue = serde_json::json!({ "operations": batch }).into();
        assert!(<semio_s_artifact_procedural_2d_editor::Generation2dPlayApp as semio_plugin::ArtifactEditor>::command_from_action("nodeGraphEdit", &mut Some(args.clone()), &mut None).is_err(), "{} is refused at admission", case["id"]);
    }
}
//#endregion 🔗️EditRows

#[test]
fn node_graph_edit_admits_the_renderer_surface_batch() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🛠️tool-machine/🧪️tests/🧫️fixtures/🧫️node-graph-edit-surface/🔣️.json")).unwrap();
    for (group, accepted) in [("accepted", true), ("refused", false)] {
        for case in fixture[group].as_array().unwrap() {
            let args: semio_framework_value::DslValue = case["args"].clone().into();
            assert_eq!(<semio_s_artifact_procedural_2d_editor::Generation2dPlayApp as semio_plugin::ArtifactEditor>::command_from_action("nodeGraphEdit", &mut Some(args), &mut None).is_ok(), accepted, "{}", case["id"]);
        }
    }
}

/// ⚖️ LAW: `setNodeParam` stores the typed literal on the operator input it names, as one edit.
#[semio_framework_async_macros::async_test]
async fn set_node_param_types_one_operator_input() {
    let mut app = app().await;
    let (node_id, key) = snapshot_read(&app).host_snapshot.widgets.iter().find_map(|widget| match widget {
        semio_framework_artifact_flow_flow::Widget::Neuron { id, .. } => Some((id.clone(), "angle".to_string())),
        _ => None,
    }).expect("the demo holds a neuron");
    send(&mut app, serde_json::json!({ "operations": [{ "operation": "setNodeParam", "nodeId": node_id, "key": key, "value": 30.0 }] })).await;
    let stored = snapshot_read(&app).host_snapshot.widgets.iter().any(|widget| matches!(widget, semio_framework_artifact_flow_flow::Widget::Neuron { id, params, .. } if *id == node_id && params.get(&key).is_some()));
    assert!(stored, "the typed input is in the document");
    assert_eq!(edit_rows(&mut app).await.len(), 1);
    close(app);
}

//#region 🧩️Authoring
/// ⚖️ LAW (language-agnostic `🧫️graph-authoring`, independently modelled by `🔬️oracle`): every authoring row, at the top level
/// and inside a cluster, gives the nodes, wires and notices the case names, every leaf applies, and the leaves' inverses
/// replayed backwards restore the document exactly.
#[test]
fn authoring_rows_edit_and_undo_as_the_fixture_says() {
    use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
    use semio_s_artifact_procedural_2d_mutations::{central_apply::apply_generation2d_mutation, inverse_generation2d_mutation};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️graph-authoring/🔣️.json")).expect("graph authoring fixture");
    let wires = |synapses: &[semio_framework_artifact_flow_flow::SynapseSpec]| {
        let mut rows: Vec<String> = synapses.iter().map(|wire| format!("{}:{}>{}:{}", wire.from, wire.from_port, wire.to, wire.to_port)).collect();
        rows.sort();
        rows
    };
    let expected = |value: &serde_json::Value| value.as_array().expect("list").iter().map(|row| row.as_str().expect("text").to_string()).collect::<Vec<_>>();
    for case in fixture["cases"].as_array().expect("cases") {
        let id = case["id"].as_str().expect("case id");
        let decode = || semio_framework_pack_json::from_json_str::<FlowHostSnapshot>(&case["before"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("case document");
        let path = case.get("path").map(|path| expected(path)).unwrap_or_default();
        let batch = serde_json::json!({ "path": path, "operations": case["operations"] });
        let payload = NodeGraphEdit { operations_json: if path.is_empty() { case["operations"].to_string() } else { batch.to_string() } };
        let (path, rows) = semio_s_artifact_procedural_2d_node_graph_edit::batch(&payload).expect("rows decode");
        let before = decode();
        let authored = author(&before, &path, &rows);
        if case["refused"].as_bool() == Some(true) {
            assert!(authored.is_err(), "{id}");
            before.retire_cold();
            continue;
        }
        let authored = authored.unwrap_or_else(|reason| panic!("{id}: {reason}"));
        let mut snapshot = Generation2dSnapshot { host_snapshot: decode(), generation: Default::default() };
        let mut inverses = Vec::new();
        for leaf in &authored.leaves {
            inverses.push(inverse_generation2d_mutation(&snapshot, leaf).expect("inverse"));
            apply_generation2d_mutation(&mut snapshot, leaf).unwrap_or_else(|messages| panic!("{id}: {messages:?}"));
        }
        let expect = &case["expect"];
        let mut nodes: Vec<String> = snapshot.host_snapshot.widgets.iter().map(|widget| semio_s_artifact_procedural_2d_model::widget_id(widget).to_string()).collect();
        nodes.sort();
        assert_eq!(nodes, expected(&expect["nodes"]), "{id}: nodes");
        assert_eq!(wires(&snapshot.host_snapshot.synapses), expected(&expect["wires"]), "{id}: wires");
        assert_eq!(authored.notices.iter().map(|notice| notice.code.0.to_string()).collect::<Vec<_>>(), expected(&expect["notices"]), "{id}: notices");
        assert!(authored.notices.iter().all(|notice| !notice.text.en.is_empty() && !notice.text.de.is_empty()), "{id}: both languages");
        if let Some(inner) = expect.get("inner") {
            let tree = snapshot.host_snapshot.widgets.iter().find_map(|widget| match widget {
                semio_framework_artifact_flow_flow::Widget::Cluster { id, tree, .. } if inner["cluster"] == id.as_str() => Some(tree),
                _ => None,
            }).expect("cluster");
            let mut held: Vec<String> = tree.neurons.iter().map(|neuron| neuron.id.clone()).collect();
            held.sort();
            assert_eq!(held, expected(&inner["nodes"]), "{id}: inner nodes");
            let mut drawn: Vec<String> = tree.synapses.iter().map(|wire| format!("{}:{}>{}:{}", wire.from, wire.from_port, wire.to, wire.to_port)).collect();
            drawn.sort();
            assert_eq!(drawn, expected(&inner["wires"]), "{id}: inner wires");
        }
        for inverse in inverses.into_iter().rev() {
            for leaf in &inverse {
                apply_generation2d_mutation(&mut snapshot, leaf).unwrap_or_else(|messages| panic!("{id}: undo {messages:?}"));
            }
            inverse.into_iter().for_each(Generation2dMutation::retire_cold);
        }
        assert!(snapshot.host_snapshot.widgets == before.widgets && snapshot.host_snapshot.synapses == before.synapses && snapshot.host_snapshot.layout == before.layout, "{id}: undo restores the document");
        authored.leaves.into_iter().for_each(Generation2dMutation::retire_cold);
        snapshot.retire_cold();
        before.retire_cold();
    }
}
//#endregion 🧩️Authoring

/// ⚖️ LAW: two operators holding typed inputs group into one cluster and the cluster dissolves back into both, under their ids
/// and with every wire.
#[test]
fn group_and_dissolve_return_the_grouped_operators() {
    use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
    use semio_s_artifact_procedural_2d_mutations::central_apply::apply_generation2d_mutation;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️graph-authoring/🔣️.json")).expect("graph authoring fixture");
    let mut document = fixture["cases"][0]["before"].clone();
    document["widgets"][3]["params"] = serde_json::json!({ "b": 2 });
    let mut snapshot = Generation2dSnapshot { host_snapshot: semio_framework_pack_json::from_json_str(&document.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("document"), generation: Default::default() };
    let ids = |snapshot: &Generation2dSnapshot| {
        let mut ids: Vec<String> = snapshot.host_snapshot.widgets.iter().map(|widget| semio_s_artifact_procedural_2d_model::widget_id(widget).to_string()).collect();
        ids.sort();
        ids
    };
    let (before, wired) = (ids(&snapshot), snapshot.host_snapshot.synapses.len());
    let edit = |snapshot: &mut Generation2dSnapshot, row: serde_json::Value| {
        let (path, rows) = semio_s_artifact_procedural_2d_node_graph_edit::batch(&NodeGraphEdit { operations_json: serde_json::json!([row]).to_string() }).expect("rows decode");
        for leaf in author(&snapshot.host_snapshot, &path, &rows).unwrap_or_else(|reason| panic!("{reason}")).leaves {
            apply_generation2d_mutation(snapshot, &leaf).unwrap_or_else(|messages| panic!("{messages:?}"));
            leaf.retire_cold();
        }
    };
    edit(&mut snapshot, serde_json::json!({ "operation": "makeCluster", "nodeIds": ["add", "mul"], "name": "Frame" }));
    let cluster = snapshot.host_snapshot.widgets.iter().find_map(|widget| match widget {
        semio_framework_artifact_flow_flow::Widget::Cluster { id, name, .. } => Some((id.clone(), name.clone())),
        _ => None,
    });
    let (cluster, name) = cluster.expect("a cluster");
    assert_eq!(name, "Frame");
    edit(&mut snapshot, serde_json::json!({ "operation": "dissolveCluster", "nodeId": cluster }));
    assert_eq!(ids(&snapshot), before);
    assert_eq!(snapshot.host_snapshot.synapses.len(), wired);
    snapshot.retire_cold();
}

/// ⚖️ LAW: a document of over a hundred inputs still takes a generation: no step of the route grows with the document.
#[semio_framework_async_macros::async_test]
async fn a_document_of_a_hundred_inputs_takes_a_generation() {
    let mut app = app().await;
    let widgets = snapshot_read(&app).host_snapshot.widgets.len();
    let rows: Vec<serde_json::Value> = (0..100).map(|_| serde_json::json!({ "operation": "duplicate", "nodeIds": ["slider"] })).collect();
    edit(&mut app, rows.into()).await;
    dispatch(&mut app, Generation2dCommand::AddGeneration(semio_s_artifact_procedural_2d_editor_commands::add_generation::AddGeneration {})).await;
    let read = snapshot_read(&app);
    assert_eq!(read.host_snapshot.widgets.len(), widgets + 100);
    let state = read.generation.as_state();
    assert_eq!(state.generations.len(), 1);
    assert!(state.generations[0].values.len() > 100, "every input is seeded: {}", state.generations[0].values.len());
    drop(read);
    close(app);
}

//#region 📋️Clipboard
/// ⚖️ LAW (language-agnostic `🧫️clipboard`, independently modelled by `🔬️oracle`): copy takes the selected nodes and the wires
/// between them, paste adds them under free ids, cut removes them, and the inverses of either edit restore the document.
#[test]
fn copy_cut_and_paste_edit_and_undo_as_the_fixture_says() {
    use semio_framework::kernel::{PasteAnchor, PastePlacement};
    use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
    use semio_s_artifact_procedural_2d_mutations::central_apply::{apply_generation2d_mutation, inverse_generation2d_mutation};
    use semio_s_artifact_procedural_2d_node_graph_edit::clipboard::{copy, cut, paste, Pasted};
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️clipboard/🔣️.json")).expect("clipboard fixture");
    let decode = || semio_framework_pack_json::from_json_str::<FlowHostSnapshot>(&fixture["document"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fixture document");
    let strings = |value: &serde_json::Value| value.as_array().expect("list").iter().map(|row| row.as_str().expect("text").to_string()).collect::<Vec<_>>();
    let check = |id: &str, leaves: Vec<Generation2dMutation>, expect: &serde_json::Value| {
        let before = decode();
        let mut snapshot = Generation2dSnapshot { host_snapshot: decode(), generation: Default::default() };
        let mut inverses = Vec::new();
        for leaf in &leaves {
            inverses.push(inverse_generation2d_mutation(&snapshot, leaf).expect("inverse"));
            apply_generation2d_mutation(&mut snapshot, leaf).unwrap_or_else(|messages| panic!("{id}: {messages:?}"));
        }
        let mut nodes: Vec<String> = snapshot.host_snapshot.widgets.iter().map(|widget| semio_s_artifact_procedural_2d_model::widget_id(widget).to_string()).collect();
        nodes.sort();
        let mut wires: Vec<String> = snapshot.host_snapshot.synapses.iter().map(|wire| format!("{}:{}>{}:{}", wire.from, wire.from_port, wire.to, wire.to_port)).collect();
        wires.sort();
        assert_eq!(nodes, strings(&expect["nodes"]), "{id}: nodes");
        assert_eq!(wires, strings(&expect["wires"]), "{id}: wires");
        for inverse in inverses.into_iter().rev() {
            for leaf in &inverse {
                apply_generation2d_mutation(&mut snapshot, leaf).unwrap_or_else(|messages| panic!("{id}: undo {messages:?}"));
            }
            inverse.into_iter().for_each(Generation2dMutation::retire_cold);
        }
        assert!(snapshot.host_snapshot.widgets == before.widgets && snapshot.host_snapshot.synapses == before.synapses && snapshot.host_snapshot.layout == before.layout, "{id}: undo restores the document");
        leaves.into_iter().for_each(Generation2dMutation::retire_cold);
        snapshot.retire_cold();
        before.retire_cold();
    };
    for case in fixture["cases"].as_array().expect("cases") {
        let id = case["id"].as_str().expect("case id");
        let document = decode();
        let selected = strings(&case["selected"]);
        let copied = copy(&document, &selected);
        assert_eq!(copied.is_some(), !case["copy"].is_null(), "{id}: copy");
        if let Some(copied) = copied {
            assert_eq!(copied.nodes, strings(&case["copy"]["nodes"]).len(), "{id}: copied nodes");
            let placement = PastePlacement { anchor: PasteAnchor::Original, position: None };
            let Ok(Pasted::Now(authored)) = paste(&document, &copied.text, &placement) else { panic!("{id}: a small paste lands at once") };
            check(id, authored.leaves, &case["paste"]);
        }
        check(id, cut(&document, &selected).expect("cut"), &case["cut"]);
        document.retire_cold();
    }
}

/// ⚖️ LAW: a paste beyond the inline bound is handed over in bounded pages that give the text back, places its widgets in
/// steps to the same graph as the one-step paste, and leaves nothing behind when dropped half way.
#[test]
fn a_large_paste_is_paged_and_built_in_steps() {
    use semio_framework::kernel::{PasteAnchor, PastePlacement};
    use semio_s_artifact_procedural_2d_node_graph_edit::clipboard::{paste, Pasted, PASTE_INLINE_BYTES, PASTE_PAGE_BYTES};
    let widgets: Vec<serde_json::Value> = (0..150).map(|row| serde_json::json!({ "kind": "inputSlider", "id": format!("n{row}"), "label": "slider", "value": 1, "min": 0, "max": 10, "step": 1 })).collect();
    let text = serde_json::json!({ "schema": "flow.host_snapshot", "camera": { "x": 0, "y": 0, "zoom": 1 }, "widgets": widgets, "synapses": [], "layout": {} }).to_string();
    assert!(text.len() > PASTE_INLINE_BYTES);
    let document = FlowHostSnapshot::default();
    let Ok(Pasted::Stepped { pages, at }) = paste(&document, &text, &PastePlacement { anchor: PasteAnchor::Original, position: None }) else { panic!("a large paste is stepped") };
    assert!(pages.iter().all(|page| page.len() <= PASTE_PAGE_BYTES));
    assert_eq!(pages.concat(), text);
    let mut dropped = PasteBuild::begin(&document, &text, at).expect("fragment");
    assert!(!dropped.step());
    drop(dropped);
    let mut build = PasteBuild::begin(&document, &text, at).expect("fragment");
    let mut steps = 1;
    while !build.step() {
        steps += 1;
    }
    assert_eq!(steps, 150usize.div_ceil(PASTE_WIDGETS_PER_STEP));
    let authored = build.finish(&document);
    assert_eq!(authored.leaves.iter().filter(|leaf| matches!(leaf, Generation2dMutation::CreateWidget(_))).count(), 150);
    authored.leaves.into_iter().for_each(Generation2dMutation::retire_cold);
    document.retire_cold();
}
//#endregion 📋️Clipboard
