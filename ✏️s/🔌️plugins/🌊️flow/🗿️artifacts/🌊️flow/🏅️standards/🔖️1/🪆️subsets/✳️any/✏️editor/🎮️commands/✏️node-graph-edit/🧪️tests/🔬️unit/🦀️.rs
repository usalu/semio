use crate::editor::flow::edit_rules::ContentEdit;
use crate::editor::flow::editor_vocabulary::FLOW_GRAPH_OPERATION_RAW_BYTES;
use semio_framework_test_fixtures::fixture_text;
use semio_s_artifact_stdio_semio_flow::schema::mutations::SemioFlowMutation;
#[allow(unused_imports)]
use crate::editor::flow::modes::edit::tools::drag::flow_drag_tool_emit;
#[allow(unused_imports)]
use crate::editor::flow::commands::patch_flow_widgets::widget_field_leaf;
#[allow(unused_imports)]
use semio_framework_tool_machine::{node_graph_edit_rows, NodeDragRecord, NodeGraphEditRow, NodePortSide};
#[allow(unused_imports)]
use crate::editor::flow::modes::edit::windows::main::config::FlowMainWindowConfig;
#[allow(unused_imports)]
use semio_plugin::NoConfig;
#[allow(unused_imports)]
use semio_plugin::NoConfigMutation;
#[allow(unused_imports)]
use crate::editor::flow::host::{apply_canvas_options, flow_content_leaves_emit, seed_host_catalogue, sync_host_selection_domains};
#[allow(unused_imports)]
use crate::{FlowMutation, FlowSnapshot};
#[allow(unused_imports)]
use flow::{neural::ColdRetire, FlowEvalSession};
#[allow(unused_imports)]
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use crate::editor::flow::commands::node_graph_edit::*;
use crate::editor::flow::unit_tests::context::{dispatch, flow_app_closing, flow_app_with_registry, render, select_graph, FlowAppFixture};
use crate::editor::flow::FlowCommand;
use semio_plugin::artifact_app_laws::{meta, settle_registered_typed_operation};
use semio_plugin::{app::TypedOperationResultLane, PluginApp};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use store::{snapshot::ArtifactPack, SpaceMember, ReferenceSpaceMember};

/// 🪟️ Reads the actual main window's public geometry after the owning app settles.
async fn published_host_snapshot(app: &mut FlowAppFixture) -> serde_json::Value {
    let rendered = render(app, crate::editor::flow::FLOW_PLAY_BODY_MAIN).await;
    let scene: semio_ui_declaration::ui::NodeGraphScene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes(&rendered).expect("Flow main scene");
    serde_json::from_str(scene.host_snapshot_json.as_deref().expect("Flow geometry publication")).expect("Flow host snapshot JSON")
}

/// 🔌️ The physical renderer's narrow connect/disconnect rows must round-trip through the real owner.
#[semio_framework_async_macros::async_test]
async fn node_graph_wire_connect_and_disconnect_republish_the_owner_assigned_synapse() {
    let mut app = flow_app_closing().await;
    let initial = published_host_snapshot(&mut app).await;
    let initial_edges = initial["synapses"].as_array().expect("initial synapses");
    let matches_edge = |edge: &serde_json::Value| edge["from"] == "slider" && edge["fromPort"] == "number" && edge["to"] == "add" && edge["toPort"] == "b";
    assert!(!initial_edges.iter().any(matches_edge), "the physical specimen starts with the target input free");
    let content_id = app.snapshot().unwrap().content.child_id.clone();
    let connect = semio_framework_value::DslValue::from(serde_json::json!({
        "operations": [{ "operation": "connect", "sourceNodeId": "slider", "sourcePortId": "number", "targetNodeId": "add", "targetPortId": "b" }]
    }));
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "nodeGraphEdit", Some(connect.clone()), &meta("renderer-wire-connect"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("wire connect admission");
    let receipt = settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("wire connect publication");
    assert_eq!(receipt.lanes, [TypedOperationResultLane::Child, TypedOperationResultLane::Ui, TypedOperationResultLane::Terminal]);
    let connected = published_host_snapshot(&mut app).await;
    let edges = connected["synapses"].as_array().unwrap();
    assert_eq!(edges.len(), initial_edges.len() + 1);
    let matches: Vec<_> = edges.iter().filter(|edge| matches_edge(edge)).collect();
    assert_eq!(matches.len(), 1, "one renderer gesture persists exactly one owner edge");
    let id = matches[0]["id"].as_str().filter(|id| !id.is_empty()).expect("owner assigned synapse identity").to_owned();
    let content = content_snapshot(&app).await;
    assert!(content.edges.iter().any(|edge| edge.id == id && edge.from.node == "slider" && edge.from.port == "number" && edge.to.node == "add" && edge.to.port == "b"));
    let disconnect = semio_framework_value::DslValue::from(serde_json::json!({ "operations": [{ "operation": "disconnect", "synapseId": id }] }));
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "nodeGraphEdit", Some(disconnect.clone()), &meta("renderer-wire-disconnect"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("wire disconnect admission");
    let receipt = settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("wire disconnect publication");
    assert_eq!(receipt.lanes, [TypedOperationResultLane::Child, TypedOperationResultLane::Ui, TypedOperationResultLane::Terminal]);
    let disconnected = published_host_snapshot(&mut app).await;
    let remaining = disconnected["synapses"].as_array().unwrap();
    assert_eq!(remaining.len(), initial_edges.len());
    assert!(initial_edges.iter().all(|edge| remaining.contains(edge)), "disconnect preserves every pre-existing synapse");
    assert!(!remaining.iter().any(matches_edge));
    assert_eq!(disconnected["layout"], initial["layout"], "wire edits do not move widgets");
    assert_eq!(app.snapshot().unwrap().content.child_id, content_id);
    assert!(!content_snapshot(&app).await.edges.iter().any(|edge| edge.id == id));
}


async fn content_snapshot(app: &FlowAppFixture) -> SemioFlowSnapshot {
    let parent = app.snapshot().expect("Flow parent snapshot");
    SemioFlowSnapshot::decode_pack(&app.child_store("content", &parent.content.child_id).await.expect("Flow content child").document_pack_bytes().await.expect("Flow content child pack")).expect("Flow content child snapshot")
}

/// 🎯️ A `delete` row names what it deletes by id (design §13.3) — never the ambient selection — and lands as the intent
/// leaves of the content child: the widget's wires first, then the widget, never a whole-content `set-snapshot`.
#[semio_framework_async_macros::async_test]
async fn a_delete_row_removes_the_named_widget_and_its_wires_as_intent_leaves() {
    let mut app = flow_app_with_registry().await;
    let content_id = app.snapshot().expect("snapshot before the delete").content.child_id.clone();
    let wired: Vec<String> = content_snapshot(&app).await.edges.iter().filter(|edge| edge.from.node == "slider" || edge.to.node == "slider").map(|edge| edge.id.clone()).collect();
    select_graph(&mut app, &["add"], &[]).await;
    dispatch(&mut app, FlowCommand::NodeGraphEdit(NodeGraphEdit { operations: vec![FlowNodeGraphEditOp::Delete { node_ids: vec!["slider".into()], synapse_ids: Vec::new() }] })).await;
    let receipt = settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("delete child publication");
    assert_eq!(receipt.lanes, [TypedOperationResultLane::Child, TypedOperationResultLane::Ui, TypedOperationResultLane::Terminal]);
    assert_eq!(app.snapshot().expect("snapshot").content.child_id, content_id, "a delete publishes through the existing content child");
    let content = content_snapshot(&app).await;
    assert!(!content.nodes.iter().any(|node| node.id == "slider"), "the named widget is gone");
    assert!(content.nodes.iter().any(|node| node.id == "add"), "the selected but unnamed widget stays");
    let rows = member_rows(&mut app).await;
    let lines: Vec<&String> = rows.iter().flat_map(|row| row.op_lines.iter()).collect();
    assert_eq!(lines.iter().filter(|line| line.starts_with("remove-edge")).count(), wired.len(), "{lines:?}");
    assert_eq!(lines.iter().filter(|line| line.starts_with("remove-node")).count(), 1, "{lines:?}");
    assert!(lines.iter().all(|line| !line.starts_with("set-snapshot")), "{lines:?}");
    let _ = render(&mut app, crate::editor::flow::FLOW_PLAY_BODY_MAIN).await;
}

/// 🔌️ A `connect` row lands as ONE `insert-edge` leaf of the content child, never a whole-content `set-snapshot`.
#[semio_framework_async_macros::async_test]
async fn a_connect_row_is_one_insert_edge_leaf() {
    let mut app = flow_app_closing().await;
    let connect = semio_framework_value::DslValue::from(serde_json::json!({ "operations": [{ "operation": "connect", "sourceNodeId": "slider", "sourcePortId": "number", "targetNodeId": "add", "targetPortId": "b" }] }));
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "nodeGraphEdit", Some(connect.clone()), &meta("renderer-wire-connect"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("connect admission");
    settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("connect publication");
    let rows = member_rows(&mut app).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].mutations.len(), 1, "{:?}", rows[0].op_lines);
    assert!(rows[0].op_lines.iter().all(|line| line.starts_with("insert-edge")), "{:?}", rows[0].op_lines);
    assert!(rows[0].mutations[0].editable, "an inserted wire is editable in history");
}

#[semio_framework_async_macros::async_test]
async fn spotlight_commit_shares_the_node_graph_edit_vocabulary() {
    use crate::editor::flow::commands::spotlight_commit;
    let mut app = flow_app_with_registry().await;
    let content_id = app.snapshot().expect("snapshot before Spotlight publication").content.child_id.clone();
    let result = dispatch(
        &mut app,
        FlowCommand::SpotlightCommit(spotlight_commit::SpotlightCommit {
            operations: vec![spotlight_commit::FlowNodeGraphEditOp::Connect { source_node_id: "slider".into(), source_port_id: "number".into(), target_node_id: "add".into(), target_port_id: "b".into() }],
        }),
    )
    .await;
    assert!(result.mutations.is_empty(), "retained Spotlight admission does not publish synchronously");
    let receipt = settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("Spotlight child publication");
    assert_eq!(receipt.lanes, [TypedOperationResultLane::Child, TypedOperationResultLane::Ui, TypedOperationResultLane::Terminal]);
    let snapshot = app.snapshot().expect("snapshot after Spotlight publication");
    assert_eq!(snapshot.content.child_id, content_id, "Spotlight must publish through the existing content child");
    let content = content_snapshot(&app).await;
    assert!(
        content.edges.iter().any(|edge| edge.from.node == "slider" && edge.from.port == "number" && edge.to.node == "add" && edge.to.port == "b"),
        "Spotlight and nodeGraphEdit share the exact valid connect vocabulary in the composed content child"
    );
}

#[semio_framework_async_macros::async_test]
async fn renderer_operation_rows_decode_through_one_closed_vocabulary() {
    let args = semio_framework_value::DslValue::from(serde_json::json!({
        "operations": [
            { "operation": "delete", "nodeIds": ["add"], "synapseIds": ["s2"] },
            { "operation": "insertPort", "nodeId": "add", "side": "output", "index": 1 },
            { "operation": "connect", "sourceNodeId": "slider", "sourcePortId": "number", "targetNodeId": "add", "targetPortId": "a" },
            { "operation": "disconnect", "synapseId": "s1" },
            { "operation": "move", "gestureId": "node-drag:3", "nodeIds": ["add", "slider"], "dx": 284.0, "dy": 48.0 }
        ]
    }));
    assert_eq!(
        operations_from_action(&args).expect("the renderer's current operation vocabulary"),
        vec![
            FlowNodeGraphEditOp::Delete { node_ids: vec!["add".into()], synapse_ids: vec!["s2".into()] },
            FlowNodeGraphEditOp::InsertPort { node_id: "add".into(), side: "output".into(), index: 1 },
            FlowNodeGraphEditOp::Connect { source_node_id: "slider".into(), source_port_id: "number".into(), target_node_id: "add".into(), target_port_id: "a".into() },
            FlowNodeGraphEditOp::Disconnect { synapse_id: "s1".into() },
            FlowNodeGraphEditOp::Move { gesture_id: "node-drag:3".into(), node_ids: vec!["add".into(), "slider".into()], dx: 284.0, dy: 48.0 },
        ]
    );
    let malformed = semio_framework_value::DslValue::from(serde_json::json!({
        "operations": [
            { "operation": "move", "gestureId": "node-drag:3", "nodeIds": ["add"], "dx": 284.0, "dy": 48.0 },
            { "operation": "move", "nodeId": "add", "x": 568.0, "y": 96.0 }
        ]
    }));
    assert!(operations_from_action(&malformed).is_err(), "one malformed row must refuse the complete operation array");
    for refused in [
        serde_json::json!({ "operation": "setHostSnapshot", "hostSnapshotJson": "{}" }),
        serde_json::json!({ "operation": "deleteSelection" }),
        serde_json::json!({ "operation": "delete", "nodeIds": [], "synapseIds": [] }),
        serde_json::json!({ "operation": "delete", "nodeIds": ["add", "add"], "synapseIds": [] }),
        serde_json::json!({ "operation": "insertPort", "nodeId": "add", "side": "left", "index": 1 }),
        serde_json::json!({ "operation": "insertPort", "nodeId": "add", "side": "input", "index": 1.5 }),
    ] {
        assert!(operations_from_action(&semio_framework_value::DslValue::from(serde_json::json!({ "operations": [refused.clone()] }))).is_err(), "{refused} is no row");
    }
}

#[semio_framework_async_macros::async_test]
async fn operation_parser_refuses_beyond_the_retained_route_row_and_wire_authorities() {
    let too_many = semio_framework_value::DslValue::from(serde_json::json!({
        "operations": (0..=crate::editor::flow::editor_vocabulary::FLOW_STORE_MAX_MUTATION_ITEMS).map(|_| serde_json::json!({ "operation": "deleteSelection" })).collect::<Vec<_>>()
    }));
    assert!(operations_from_action(&too_many).is_err(), "the parser must refuse before walking row 257");

    let oversized = semio_framework_value::DslValue::from(serde_json::json!({
        "operations": [{ "operation": "move", "gestureId": "node-drag:3", "nodeIds": ["x".repeat(crate::editor::flow::editor_vocabulary::FLOW_GRAPH_OPERATION_RAW_BYTES)], "dx": 1.0, "dy": 2.0 }]
    }));
    assert!(operations_from_action(&oversized).is_err(), "the parser must share the retained route's 16 KiB wire authority");
}

#[semio_framework_async_macros::async_test]
async fn node_graph_move_wire_publishes_the_requested_widget_layout() {
    let mut app = flow_app_closing().await;
    let content_id = app.snapshot().expect("snapshot before nodeGraphEdit move").content.child_id.clone();
    let initial = app.snapshot().expect("snapshot before nodeGraphEdit move").to_host_snapshot();
    assert!(initial.widgets.iter().any(|widget| crate::schema::widget_id(widget) == "add"), "the real starter graph must contain the renderer's move target");
    let initial_position = initial.layout.get("add").map_or((0.0, 0.0), |layout| (layout.x, layout.y));
    initial.retire_cold();
    assert_eq!(initial_position, (0.0, 0.0), "the move law must observe the target's actual starting position");
    let args = semio_framework_value::DslValue::from(serde_json::json!({
        "operations": [{ "operation": "move", "gestureId": "node-drag:3", "nodeIds": ["add"], "dx": 284.0, "dy": 48.0 }]
    }));
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "nodeGraphEdit", Some(args.clone()), &meta("flow-node-graph-move"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("nodeGraphEdit move admission");
    let receipt = settle_registered_typed_operation(&mut app.0, 1, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("nodeGraphEdit move publication");
    assert_eq!(receipt.lanes, [TypedOperationResultLane::Child, TypedOperationResultLane::Ui, TypedOperationResultLane::Terminal]);
    let snapshot = app.snapshot().expect("snapshot after nodeGraphEdit move");
    assert_eq!(snapshot.content.child_id, content_id, "nodeGraphEdit move must publish through the existing content child");
    let content = content_snapshot(&app).await;
    let moved = content.nodes.iter().find(|node| node.id == "add").map(|node| (node.position.x, node.position.y));
    assert_eq!(moved, Some((284.0, 48.0)), "the renderer's gesture record must survive strict wire parsing and move the node by its offset from its base");
    let rendered = render(&mut app, crate::editor::flow::FLOW_PLAY_BODY_MAIN).await;
    let scene: semio_ui_declaration::ui::NodeGraphScene = semio_plugin::artifact_app_laws::decode_fixture_scene_with_lanes(&rendered).expect("moved Flow main scene");
    let published: serde_json::Value = serde_json::from_str(scene.host_snapshot_json.as_deref().expect("Flow main publishes its host snapshot geometry")).expect("published Flow host snapshot JSON");
    assert_eq!(published["layout"]["add"], serde_json::json!({ "x": 284.0, "y": 48.0 }), "the next public scene republishes the persisted position through WGPU's active hostSnapshotJson geometry authority");
}

#[semio_framework_async_macros::async_test]
async fn node_graph_edit_rejects_an_unknown_operation_instead_of_dropping_it() {
    let mut app = flow_app_closing().await;
    let args = semio_framework_value::DslValue::from(serde_json::json!({
        "operations": [
            { "operation": "move", "gestureId": "node-drag:3", "nodeIds": ["add"], "dx": 284.0, "dy": 48.0 },
            { "operation": "teleport", "nodeId": "add", "x": 568.0, "y": 96.0 }
        ]
    }));
    let result = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "nodeGraphEdit", Some(args.clone()), &meta("flow-node-graph-invalid"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await;
    assert!(result.is_err(), "one malformed operation must reject the whole bounded edit before its valid prefix is admitted");
    assert!(!app.has_pending_typed_operations(), "atomic refusal cannot leave a retained operation to publish the valid prefix");
    let content = content_snapshot(&app).await;
    let add = content.nodes.iter().find(|node| node.id == "add").expect("starter add node");
    assert_eq!((add.position.x, add.position.y), (0.0, 0.0), "atomic refusal cannot move the valid prefix's target");
}

//#region 🔖️ComposedChildHistory
/// ✋️ Releases a drag of `nodes` by `(dx, dy)` — the node-graph gesture record both hosts dispatch (design §13.3) — and
/// settles its retained publication.
async fn release_drag(app: &mut FlowAppFixture, nodes: &[&str], dx: f64, dy: f64) {
    release_drag_as(app, &meta("renderer-node-drag"), nodes, dx, dy).await;
}

/// 🎭️ [`release_drag`] dispatched by `metadata`'s actor on `metadata`'s instance.
async fn release_drag_as(app: &mut FlowAppFixture, metadata: &semio_plugin::ActionMeta, nodes: &[&str], dx: f64, dy: f64) {
    let args = semio_framework_value::DslValue::from(serde_json::json!({ "operations": [{ "operation": "move", "gestureId": "node-drag:9", "nodeIds": nodes, "dx": dx, "dy": dy }] }));
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "nodeGraphEdit", Some(args.clone()), metadata, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("node drag admission");
    settle_registered_typed_operation(&mut app.0, metadata.instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("node drag publication");
}

/// 🧩️ Every history row that lists composed-member mutations, oldest first.
async fn member_rows(app: &mut FlowAppFixture) -> Vec<semio_framework::kernel::HistoryEntry> {
    let mut rows: Vec<_> = app.history_snapshot().await.expect("history").upserts.into_iter().filter(|entry| entry.mutations.iter().any(|mutation| mutation.store.is_some())).collect();
    rows.sort_by_key(|entry| entry.seq);
    rows
}

fn node_position(content: &SemioFlowSnapshot, id: &str) -> (f64, f64) {
    content.nodes.iter().find(|node| node.id == id).map(|node| (node.position.x, node.position.y)).unwrap_or_else(|| panic!("node {id}"))
}

/// ⏪️ Runs one history-edit verb and answers its output (a refusal is a `{rejected}` output, a fault fails the law).
async fn history_edit(app: &mut FlowAppFixture, verb: &str, args: Vec<(&str, semio_framework_value::DslValue)>) -> semio_framework_value::DslValue {
    history_edit_as(app, &meta(semio_os_kernel::LOCAL_ACTOR_ID), verb, args).await
}

/// 🎭️ [`history_edit`] dispatched by `metadata`'s actor on `metadata`'s instance.
async fn history_edit_as(app: &mut FlowAppFixture, metadata: &semio_plugin::ActionMeta, verb: &str, args: Vec<(&str, semio_framework_value::DslValue)>) -> semio_framework_value::DslValue {
    let args = semio_framework_value::DslValue::Object(args.into_iter().map(|(key, value)| (key.to_string(), value)).collect());
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, verb, Some(args.clone()), metadata, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.unwrap_or_else(|fault| panic!("{verb}: {fault:?}")).output
}

/// ✏️ Edits the drag `mutation` of member `store` to `dx = 100` through time travel, accepts it and waits for the review.
async fn edit_drag_offset(app: &mut FlowAppFixture, metadata: &semio_plugin::ActionMeta, store: &str, mutation: String) {
    let begun = history_edit_as(app, metadata, "historyEditBegin", vec![("mutationId", semio_framework_value::DslValue::String(mutation)), ("store", semio_framework_value::DslValue::String(store.into()))]).await;
    assert!(begun.get("rejected").is_none(), "{begun:?}");
    let input = history_edit_as(app, metadata, "historyEditInput", vec![("path", semio_framework_value::DslValue::String("/dx".into())), ("value", semio_framework_value::DslValue::float(100.0))]).await;
    assert!(input.get("rejected").is_none(), "{input:?}");
    history_edit_as(app, metadata, "historyEditAccept", Vec::new()).await;
    pump_time_travel(app, |stage| stage != Some(semio_framework::kernel::HistoryTimeTravelStage::Replaying)).await;
    assert_eq!(time_travel_stage(app).await, Some(semio_framework::kernel::HistoryTimeTravelStage::Reviewing));
}

/// 🌿️ Finalizes the reviewed session as the new alternative `name` and waits until it closed.
async fn finalize_as_alternative(app: &mut FlowAppFixture, metadata: &semio_plugin::ActionMeta, name: &str) {
    history_edit_as(app, metadata, "historyEditFinalize", Vec::new()).await;
    let committed = history_edit_as(app, metadata, "historyEditCommit", vec![("name", semio_framework_value::DslValue::String(name.into()))]).await;
    assert!(committed.get("rejected").is_none(), "{committed:?}");
    pump_time_travel(app, |stage| stage.is_none()).await;
}

async fn member_alternative(app: &FlowAppFixture) -> Option<String> {
    let parent = app.snapshot().expect("Flow parent snapshot");
    app.child_store("content", &parent.content.child_id).await.expect("Flow content child").current_alternative_id().await
}

async fn time_travel_stage(app: &mut FlowAppFixture) -> Option<semio_framework::kernel::HistoryTimeTravelStage> {
    app.history_snapshot().await.expect("history").time_travel.map(|status| status.stage)
}

async fn pump_time_travel(app: &mut FlowAppFixture, done: impl Fn(Option<semio_framework::kernel::HistoryTimeTravelStage>) -> bool) {
    for _ in 0..10_000 {
        if done(time_travel_stage(app).await) {
            return;
        }
        app.0.advance_typed_operation_publication(&mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("a driver turn");
        while app.take_typed_operation_ui_progress().is_some() {}
    }
    panic!("the history edit never settled: {:?}", time_travel_stage(app).await);
}

/// ⚖️ LAW (design §12, §13.3): a released node drag is ONE tool transaction that lands ONE relative `drag-nodes` edit in
/// the composed content child; the history lists it as one row carrying that transaction, its mutation row labelled from
/// the child's leaf, naming the member store and editable.
#[semio_framework_async_macros::async_test]
async fn a_node_drag_is_one_child_transaction_row_naming_its_member_store() {
    let mut app = flow_app_closing().await;
    let content_id = app.snapshot().expect("snapshot").content.child_id.clone();
    release_drag(&mut app, &["add"], 284.0, 48.0).await;
    assert_eq!(node_position(&content_snapshot(&app).await, "add"), (284.0, 48.0));
    let rows = member_rows(&mut app).await;
    assert_eq!(rows.len(), 1, "one drag is one row: {rows:?}");
    let row = &rows[0];
    let transaction = row.transaction.as_ref().expect("the drag row carries its transaction");
    assert_eq!(transaction.tool, "s.flow.flow@1/*#editor#nodeGraphEdit");
    assert!(transaction.id.starts_with("tx-"), "{}", transaction.id);
    assert_eq!(row.mutations.len(), 1, "one leaf: {:?}", row.mutations);
    let mutation = &row.mutations[0];
    assert_eq!(mutation.store.as_deref(), Some(format!("content/{content_id}").as_str()));
    assert!(mutation.editable, "a drag's inputs are editable");
    assert_eq!(row.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En), "Drag 1 node by (284, 48)");
    assert_eq!(mutation.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De), "1 Knoten um (284; 48) ziehen");
}

/// ⚖️ LAW (design §19.1, audit F5): a release that drew a wire and dragged a node is ONE row labelled by the drag, though
/// the wire's `insert-edge` lands before the relative `drag-nodes`.
#[semio_framework_async_macros::async_test]
async fn a_release_that_wires_and_drags_is_labelled_by_the_drag() {
    let mut app = flow_app_closing().await;
    let args = semio_framework_value::DslValue::from(serde_json::json!({ "operations": [
        { "operation": "connect", "sourceNodeId": "slider", "sourcePortId": "number", "targetNodeId": "add", "targetPortId": "b" },
        { "operation": "move", "gestureId": "node-drag:4", "nodeIds": ["add"], "dx": 10.0, "dy": 0.0 }
    ] }));
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "nodeGraphEdit", Some(args.clone()), &meta("renderer-node-drag"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("wire and drag admission");
    settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("wire and drag publication");
    let rows = member_rows(&mut app).await;
    assert_eq!(rows.len(), 1, "one release is one row: {rows:?}");
    assert!(rows[0].op_lines.first().is_some_and(|line| line.starts_with("insert-edge")), "{:?}", rows[0].op_lines);
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../../../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧫️fixtures/🧫️composed-child-history/🔣️.json")).expect("independent composed history JSON oracle");
    let expected = &fixture["cases"].as_array().expect("history cases").iter().find(|case| case["id"] == "declared-child-intent-follows-structural-support").expect("mixed gesture contract")["expected"]["groups"][0]["label"];
    assert_eq!(rows[0].label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En), expected["en"].as_str().expect("English intent label"));
    assert_eq!(rows[0].label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De), expected["de"].as_str().expect("German intent label"));
}

/// ⚖️ LAW (design §12): time travel on a composed child's mutation runs on that member store — editing the drag's `dx`
/// previews on the main window without touching the committed member, the replay reviews, and the overwrite folds the
/// edited offset into the member, which the parent's scene then shows.
#[semio_framework_async_macros::async_test]
async fn editing_a_node_drag_offset_replays_the_member_and_the_parent_scene_follows() {
    let mut app = flow_app_closing().await;
    let store = format!("content/{}", app.snapshot().expect("snapshot").content.child_id);
    release_drag(&mut app, &["add"], 284.0, 48.0).await;
    let mutation = member_rows(&mut app).await[0].mutations[0].mutation_id.clone();
    let begun = history_edit(&mut app, "historyEditBegin", vec![("mutationId", semio_framework_value::DslValue::String(mutation)), ("store", semio_framework_value::DslValue::String(store.clone()))]).await;
    assert!(begun.get("rejected").is_none(), "{begun:?}");
    let input = history_edit(&mut app, "historyEditInput", vec![("path", semio_framework_value::DslValue::String("/dx".into())), ("value", semio_framework_value::DslValue::float(100.0))]).await;
    assert!(input.get("rejected").is_none(), "{input:?}");
    assert_eq!(published_host_snapshot(&mut app).await["layout"]["add"], serde_json::json!({ "x": 100.0, "y": 48.0 }), "the main window renders the member's preview");
    assert_eq!(node_position(&content_snapshot(&app).await, "add"), (284.0, 48.0), "editing never touches the committed member");
    history_edit(&mut app, "historyEditAccept", Vec::new()).await;
    pump_time_travel(&mut app, |stage| stage != Some(semio_framework::kernel::HistoryTimeTravelStage::Replaying)).await;
    assert_eq!(time_travel_stage(&mut app).await, Some(semio_framework::kernel::HistoryTimeTravelStage::Reviewing));
    history_edit(&mut app, "historyEditFinalize", Vec::new()).await;
    let committed = history_edit(&mut app, "historyEditCommit", vec![("choice", semio_framework_value::DslValue::String("overwrite".into()))]).await;
    assert!(committed.get("rejected").is_none(), "{committed:?}");
    pump_time_travel(&mut app, |stage| stage.is_none()).await;
    assert_eq!(node_position(&content_snapshot(&app).await, "add"), (100.0, 48.0), "the overwrite folds the edited offset into the member");
    assert_eq!(store, format!("content/{}", app.snapshot().expect("snapshot").content.child_id), "the parent never re-mints the live child");
    assert_eq!(published_host_snapshot(&mut app).await["layout"]["add"], serde_json::json!({ "x": 100.0, "y": 48.0 }), "the parent re-derives its scene from the replayed member");
    let edited = &member_rows(&mut app).await[0].mutations[0];
    assert!(edited.superseded && !edited.withdrawn, "the drag row shows its superseded input: {edited:?}");
    assert_eq!(edited.label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En), "Drag 1 node by (100, 48)", "the row reads the effective input");
}

/// ⚖️ LAW (design §12, §9.5): finalizing a member edit as a NEW ALTERNATIVE branches the member store (the commit of its
/// pending edits, a `Branch` at its head, the supersession scoped to the branch) and views the branch; the parent keeps
/// the live child — same id, never re-minted or retired — and re-derives its scene from the branch's replayed head.
#[semio_framework_async_macros::async_test]
async fn finalizing_a_member_edit_as_a_new_alternative_branches_the_member_and_keeps_the_live_child() {
    let mut app = flow_app_closing().await;
    let store = format!("content/{}", app.snapshot().expect("snapshot").content.child_id);
    release_drag(&mut app, &["add"], 284.0, 48.0).await;
    let line = member_alternative(&app).await;
    let mutation = member_rows(&mut app).await[0].mutations[0].mutation_id.clone();
    edit_drag_offset(&mut app, &meta(semio_os_kernel::LOCAL_ACTOR_ID), &store, mutation).await;
    finalize_as_alternative(&mut app, &meta(semio_os_kernel::LOCAL_ACTOR_ID), "Closer").await;
    assert_eq!(store, format!("content/{}", app.snapshot().expect("snapshot").content.child_id), "the parent never re-mints the live child");
    let branch = member_alternative(&app).await;
    assert!(branch.is_some() && branch != line, "the member views its new alternative: {line:?} -> {branch:?}");
    assert_eq!(node_position(&content_snapshot(&app).await, "add"), (100.0, 48.0), "the branch folds the edited offset");
    assert_eq!(published_host_snapshot(&mut app).await["layout"]["add"], serde_json::json!({ "x": 100.0, "y": 48.0 }), "the parent re-derives its scene from the branch");
    let edited = &member_rows(&mut app).await[0].mutations[0];
    assert!(edited.superseded && !edited.withdrawn, "on the branch the drag row shows its superseded input: {edited:?}");
}

/// ⚖️ LAW (design §12, §2): a member finalize reaches the other replica on the member's lane of the parent's backbone —
/// every transition it authored, so a new alternative's commit and `Branch` arrive with its scoped `Supersede` — and both
/// replicas hold the complete shared journal while each retains its own viewed alternative (design §22.3).
#[semio_framework_async_macros::async_test]
async fn a_member_finalize_reaches_the_other_replica_on_the_member_lane() {
    use store::os_store::backbone::MemoryBackbone;
    let fixture: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🎮️commands/✏️node-graph-edit/🧪️tests/🧫️fixtures/👁️replica-head/🔣️.json")).expect("neutral replica head witness");
    let actors = fixture["actors"].as_array().expect("actors");
    let mut instance_a = crate::editor::flow::unit_tests::context::flow_app_with_actor(semio_os_kernel::ActorId(actors[0].as_str().unwrap().into())).await;
    let mut instance_b = crate::editor::flow::unit_tests::context::flow_app_with_actor(semio_os_kernel::ActorId(actors[1].as_str().unwrap().into())).await;
    let metadata_a = semio_plugin::ActionMeta { instance_id: u32::try_from(fixture["instances"][0].as_u64().unwrap()).unwrap(), ..meta(actors[0].as_str().unwrap()) };
    let metadata_b = semio_plugin::ActionMeta { instance_id: u32::try_from(fixture["instances"][1].as_u64().unwrap()).unwrap(), ..meta(actors[1].as_str().unwrap()) };
    instance_a.bind_instance_id(metadata_a.instance_id).await;
    instance_b.bind_instance_id(metadata_b.instance_id).await;
    let (backbone_a, backbone_b) = MemoryBackbone::pair("mem://flow-member-history", "mem://flow-member-history").await;
    instance_a.attach_backbone(store::os_store::backbone::Backbones::Memory(backbone_a)).await.expect("attach a");
    instance_b.attach_backbone(store::os_store::backbone::Backbones::Memory(backbone_b)).await.expect("attach b");
    let store = format!("content/{}", instance_a.snapshot().expect("snapshot").content.child_id);
    let node = fixture["node"].as_str().unwrap();
    let position = |field: &str| (fixture[field][0].as_f64().unwrap(), fixture[field][1].as_f64().unwrap());
    let drag = position("drag");
    release_drag_as(&mut instance_a, &metadata_a, &[node], drag.0, drag.1).await;
    instance_b.0.tick_backbone(&mut semio_plugin::artifact_app_laws::fixture_identity(), instance_b.1.cx()).await.expect("b folds a's drag");
    assert_eq!(node_position(&content_snapshot(&instance_b).await, node), drag, "b holds a's drag");
    let peer_head = member_alternative(&instance_b).await;
    assert_eq!(serde_json::to_value(&peer_head).unwrap(), fixture["peerAlternative"]);
    let content_id = instance_a.snapshot().unwrap().content.child_id.clone();
    let prior_payload = instance_a.child_store("content", &content_id).await.unwrap().event_log_payload().await.expect("prior shared journal");
    let prior_ids: std::collections::BTreeSet<_> = store::os_spr::decode_envelopes(&prior_payload).unwrap().into_iter().map(|event| event.mutation_id).collect();
    let mutation = member_rows(&mut instance_a).await[0].mutations[0].mutation_id.clone();
    edit_drag_offset(&mut instance_a, &metadata_a, &store, mutation).await;
    finalize_as_alternative(&mut instance_a, &metadata_a, "Closer").await;
    instance_b.0.tick_backbone(&mut semio_plugin::artifact_app_laws::fixture_identity(), instance_b.1.cx()).await.expect("b folds a's member finalize");
    assert_eq!(node_position(&content_snapshot(&instance_a).await, node), position("authorAfterFinalize"), "the author views its edited branch");
    assert!(member_alternative(&instance_a).await.is_some(), "the author views its new alternative");
    assert_eq!(node_position(&content_snapshot(&instance_b).await, node), position("peerAfterFinalize"), "shared registration preserves the peer's own trunk projection");
    assert_eq!(member_alternative(&instance_b).await, peer_head, "the peer retains its local viewed alternative");
    let author_payload = instance_a.child_store("content", &content_id).await.unwrap().event_log_payload().await.expect("author shared journal");
    let peer_payload = instance_b.child_store("content", &content_id).await.unwrap().event_log_payload().await.expect("peer shared journal");
    let canonical = |payload: &[u8]| {
        let mut events = store::os_spr::decode_envelopes(payload).expect("native shared event decode");
        events.sort_by(|left, right| left.mutation_id.0.cmp(&right.mutation_id.0));
        let json = serde_json::to_value(store::os_spr::encode_envelopes(&events)).expect("independent shared event JSON");
        serde_json::from_str::<serde_json::Value>(&serde_json::to_string(&json).unwrap()).expect("independent shared event JSON roundtrip")
    };
    assert_eq!(canonical(&peer_payload), canonical(&author_payload), "every committed edit and scoped history transition reaches the peer");
    let transitions: Vec<&str> = store::os_spr::decode_envelopes(&peer_payload).unwrap().iter().filter(|event| !prior_ids.contains(&event.mutation_id)).filter_map(|event| match store::os_spr::history_transition_from_envelope(event).expect("history event") {
        Some(store::os_spr::HistoryTransition::Commit(_)) => Some("commit"),
        Some(store::os_spr::HistoryTransition::Branch { .. }) => Some("branch"),
        Some(store::os_spr::HistoryTransition::Supersede(_)) => Some("supersede"),
        _ => None,
    }).collect();
    assert_eq!(serde_json::to_value(&transitions).unwrap(), fixture["authoredTransitions"]);
    assert_eq!(content_snapshot(&instance_a).await.nodes.len(), content_snapshot(&instance_b).await.nodes.len());
    instance_a.detach_backbone().await.expect("a releases its backbone");
    instance_b.detach_backbone().await.expect("b releases its backbone");
}

/// ⚖️ LAW (design §12): withdrawing a composed child's drag in history puts the node back where it was, on the member and
/// on the parent's scene.
#[semio_framework_async_macros::async_test]
async fn withdrawing_a_node_drag_in_history_puts_the_node_back() {
    let mut app = flow_app_closing().await;
    let store = format!("content/{}", app.snapshot().expect("snapshot").content.child_id);
    release_drag(&mut app, &["add"], 284.0, 48.0).await;
    let mutation = member_rows(&mut app).await[0].mutations[0].mutation_id.clone();
    history_edit(&mut app, "historyEditBegin", vec![("mutationId", semio_framework_value::DslValue::String(mutation)), ("store", semio_framework_value::DslValue::String(store))]).await;
    history_edit(&mut app, "historyEditWithdraw", Vec::new()).await;
    history_edit(&mut app, "historyEditAccept", Vec::new()).await;
    pump_time_travel(&mut app, |stage| stage != Some(semio_framework::kernel::HistoryTimeTravelStage::Replaying)).await;
    history_edit(&mut app, "historyEditFinalize", Vec::new()).await;
    history_edit(&mut app, "historyEditCommit", vec![("choice", semio_framework_value::DslValue::String("overwrite".into()))]).await;
    pump_time_travel(&mut app, |stage| stage.is_none()).await;
    assert_eq!(node_position(&content_snapshot(&app).await, "add"), (0.0, 0.0), "the withdrawn drag moves nothing");
    assert_eq!(published_host_snapshot(&mut app).await["layout"]["add"], serde_json::json!({ "x": 0.0, "y": 0.0 }));
    assert!(member_rows(&mut app).await[0].mutations[0].withdrawn);
}

/// ⚖️ LAW (design §12): a replay whose report blocks — a later drag lost the node a withdrawn insert added
/// (`mutation.target-missing`) — refuses to finalize and leaves the member and the parent's scene untouched on exit.
#[semio_framework_async_macros::async_test]
async fn a_blocking_member_replay_refuses_to_finalize_and_exits_with_zero_trace() {
    let mut app = flow_app_closing().await;
    let store = format!("content/{}", app.snapshot().expect("snapshot").content.child_id);
    let before: Vec<String> = content_snapshot(&app).await.nodes.iter().map(|node| node.id.clone()).collect();
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "addWidget", Some(semio_framework_value::DslValue::from(serde_json::json!({ "kind": "inputNote", "x": 40.0, "y": 40.0 }))), &meta("add-widget"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("addWidget admission");
    settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("addWidget publication");
    let added = content_snapshot(&app).await.nodes.iter().map(|node| node.id.clone()).find(|id| !before.contains(id)).expect("the added node");
    release_drag(&mut app, &[added.as_str()], 10.0, 0.0).await;
    let rows = member_rows(&mut app).await;
    let insert = rows.iter().flat_map(|row| row.mutations.iter()).find(|mutation| mutation.editable && rows.last().is_some_and(|last| !last.mutations.iter().any(|drag| drag.mutation_id == mutation.mutation_id))).expect("the insert's mutation row").mutation_id.clone();
    history_edit(&mut app, "historyEditBegin", vec![("mutationId", semio_framework_value::DslValue::String(insert)), ("store", semio_framework_value::DslValue::String(store))]).await;
    history_edit(&mut app, "historyEditWithdraw", Vec::new()).await;
    history_edit(&mut app, "historyEditAccept", Vec::new()).await;
    pump_time_travel(&mut app, |stage| stage != Some(semio_framework::kernel::HistoryTimeTravelStage::Replaying)).await;
    let status = app.history_snapshot().await.expect("history").time_travel.expect("a reviewing session");
    assert!(status.blocking, "the lost target blocks the replay: {status:?}");
    let finalized = history_edit(&mut app, "historyEditFinalize", Vec::new()).await;
    assert!(finalized.get("rejected").is_some(), "a blocking report refuses to finalize: {finalized:?}");
    history_edit(&mut app, "historyEditExit", Vec::new()).await;
    pump_time_travel(&mut app, |stage| stage.is_none()).await;
    assert_eq!(node_position(&content_snapshot(&app).await, &added), (50.0, 40.0), "exit leaves the committed member untouched");
}

/// 🎚️ One inline-slider dispatch of the press `gesture` (design §13.1): the absolute `setSlider` row with the press's own
/// `gesture`, the release adding `commit`, a cancel naming its `abort` reason; settles whatever it published.
async fn slide(app: &mut FlowAppFixture, gesture: &str, value: Option<f64>, phase: Option<(&str, semio_framework_value::DslValue)>) {
    let operations: Vec<serde_json::Value> = value.map(|value| serde_json::json!({ "operation": "setSlider", "widgetId": "slider", "value": value })).into_iter().collect();
    let mut args = vec![("operations".to_string(), semio_framework_value::DslValue::from(serde_json::Value::Array(operations))), ("gesture".to_string(), semio_framework_value::DslValue::String(gesture.into()))];
    args.extend(phase.map(|(key, value)| (key.to_string(), value)));
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "nodeGraphEdit", Some(semio_framework_value::DslValue::Object(args)), &crate::editor::flow::unit_tests::context::flow_main_window_meta(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("slider dispatch admission");
    let _ = settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

fn slider_value(content: &SemioFlowSnapshot) -> Option<String> {
    content.nodes.iter().find(|node| node.id == "slider").and_then(|node| node.params.iter().find(|param| param.key == "value")).map(|param| param.value.clone())
}

/// ⚖️ LAW (design §13.1, §12): a dragged inline slider's ticks stay provisional in the press, and the release lands ONE
/// absolute `set-node-param` edit in the composed content child, stamped with the press's transaction and listed as ONE
/// history row naming its member store; a press the host cancels leaves zero trace.
#[semio_framework_async_macros::async_test]
async fn a_dragged_inline_slider_is_one_child_transaction_and_a_cancel_leaves_zero_trace() {
    let mut app = flow_app_closing().await;
    let store = format!("content/{}", app.snapshot().expect("snapshot").content.child_id);
    let start = slider_value(&content_snapshot(&app).await);
    slide(&mut app, "slider:1", Some(4.0), None).await;
    slide(&mut app, "slider:1", Some(5.0), None).await;
    assert_eq!(slider_value(&content_snapshot(&app).await), start, "ticks publish nothing");
    assert!(member_rows(&mut app).await.is_empty(), "ticks list no history row");
    slide(&mut app, "slider:1", Some(6.0), Some(("commit", semio_framework_value::DslValue::Bool(true)))).await;
    assert_eq!(slider_value(&content_snapshot(&app).await).as_deref(), Some("6"), "the release lands the value the knob ended on");
    let rows = member_rows(&mut app).await;
    assert_eq!(rows.len(), 1, "one press is one row: {rows:?}");
    assert!(rows[0].transaction.as_ref().is_some_and(|transaction| transaction.tool == "s.flow.flow@1/*#editor#nodeGraphEdit"), "{:?}", rows[0].transaction);
    assert_eq!(rows[0].mutations.len(), 1, "one absolute leaf: {:?}", rows[0].mutations);
    assert_eq!(rows[0].mutations[0].store.as_deref(), Some(store.as_str()));
    slide(&mut app, "slider:2", Some(9.0), None).await;
    slide(&mut app, "slider:2", None, Some(("abort", semio_framework_value::DslValue::String("captureLost".into())))).await;
    assert_eq!(slider_value(&content_snapshot(&app).await).as_deref(), Some("6"), "a cancelled press leaves zero trace");
    assert_eq!(member_rows(&mut app).await.len(), 1, "a cancelled press lists no row");
}

/// ⚖️ LAW (design §13.1): an inspector value edit is the ABSOLUTE `set-node-param` leaf of the content child — never a
/// whole-content `set-snapshot`, never a coalesced amend — and a value the widget already holds is no edit.
#[semio_framework_async_macros::async_test]
async fn patching_a_widget_value_is_one_absolute_node_param_leaf() {
    let mut app = flow_app_closing().await;
    let patch = |value: &str| semio_framework_value::DslValue::from(serde_json::json!({ "widgetIds": ["slider"], "field": "value", "value": value }));
    semio_plugin::artifact_app_laws::dispatch_fixture_app_command(&mut app.0, "patchFlowWidgets", Some(patch("7.5")), &crate::editor::flow::unit_tests::context::flow_main_window_meta(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("patch admission");
    settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("patch publication");
    assert_eq!(slider_value(&content_snapshot(&app).await).as_deref(), Some("7.5"));
    let rows = member_rows(&mut app).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].mutations.len(), 1, "one leaf, not a whole-content snapshot: {:?}", rows[0].mutations);
    assert!(rows[0].op_lines.iter().all(|line| !line.contains("set-snapshot")), "{:?}", rows[0].op_lines);
    semio_plugin::artifact_app_laws::dispatch_fixture_app_command(&mut app.0, "patchFlowWidgets", Some(patch("7.5")), &crate::editor::flow::unit_tests::context::flow_main_window_meta(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("unchanged patch admission");
    let _ = settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(member_rows(&mut app).await.len(), 1, "a value the widget already holds is no edit");
}
//#endregion 🔖️ComposedChildHistory

//#region 🔖️IntentRows
/// ⚖️ LAW: an `insertWired` row adds the operator and its one wire in one dispatch, and a port type the wire cannot carry adds nothing.
#[semio_framework_async_macros::async_test]
async fn a_wire_dropped_on_nothing_inserts_one_wired_operator_as_one_edit() {
    let mut app = flow_app_closing().await;
    let before = content_snapshot(&app).await;
    let insert = |port: &str| semio_framework_value::DslValue::from(serde_json::json!({ "operations": [{ "operation": "insertWired", "neuronKind": "math.add", "x": 420.0, "y": 80.0, "nodeId": "slider", "portId": "number", "direction": "output", "newPortId": port }] }));
    for port in ["absent", "a"] {
        semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "nodeGraphEdit", Some(insert(port)), &crate::editor::flow::unit_tests::context::flow_main_window_meta(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("insert admission");
        let _ = settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
        if port == "absent" {
            assert_eq!(content_snapshot(&app).await, before, "a wire that cannot be drawn adds no operator");
        }
    }
    let after = content_snapshot(&app).await;
    let added: Vec<_> = after.nodes.iter().filter(|node| before.nodes.iter().all(|known| known.id != node.id)).collect();
    assert_eq!(added.len(), 1, "{added:?}");
    assert_eq!((added[0].position.x, added[0].position.y), (420.0, 80.0));
    assert!(after.edges.iter().any(|edge| edge.from.node == "slider" && edge.from.port == "number" && edge.to.node == added[0].id && edge.to.port == "a"), "{:?}", after.edges);
    assert_eq!(member_rows(&mut app).await.len(), 1, "one gesture is one history row");
}

/// ⚖️ LAW: grouping a selection that holds an output node keeps that node outside the cluster and feeds it from a cluster output.
#[semio_framework_async_macros::async_test]
async fn grouping_leaves_output_nodes_outside_and_feeds_them_from_the_cluster() {
    let mut app = flow_app_closing().await;
    let group = semio_framework_value::DslValue::from(serde_json::json!({ "operations": [{ "operation": "makeCluster", "nodeIds": ["slider", "add", "preview"], "name": "Sum" }] }));
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "nodeGraphEdit", Some(group), &crate::editor::flow::unit_tests::context::flow_main_window_meta(), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("group admission");
    settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("group publication");
    let after = content_snapshot(&app).await;
    let cluster = after.nodes.iter().find(|node| node.kind == "cluster").expect("a cluster");
    assert!(after.nodes.iter().any(|node| node.id == "preview"), "the output node stays outside: {:?}", after.nodes);
    assert!(!after.nodes.iter().any(|node| node.id == "add" || node.id == "slider"), "{:?}", after.nodes);
    assert!(after.edges.iter().any(|edge| edge.from.node == cluster.id && edge.to.node == "preview"), "{:?}", after.edges);
}

static NODE_GRAPH_EDIT_ROWS_JSON: std::sync::LazyLock<&'static str> = std::sync::LazyLock::new(|| fixture_text!("../../../../../../../../../../../../../../🧰️framework/🔨️modules/🛠️tool-machine/🧪️tests/🧫️fixtures/🧫️node-graph-edit-rows/🔣️.json"));

/// ⚖️ LAW (design §13.3): the flow guest decodes every row of the shared node-graph edit vocabulary the fixture accepts
/// and refuses every row it refuses — among them the whole-fixture `setHostSnapshot` and the ambient `deleteSelection`.
#[semio_framework_async_macros::async_test]
async fn the_guest_reads_exactly_the_shared_node_graph_edit_rows() {
    let fixture: serde_json::Value = serde_json::from_str((*NODE_GRAPH_EDIT_ROWS_JSON)).expect("node-graph edit rows fixture");
    for case in fixture["accepted"].as_array().expect("accepted rows") {
        let args = semio_framework_value::DslValue::from(serde_json::json!({ "operations": [case["row"].clone()] }));
        assert_eq!(operations_from_action(&args).map(|rows| rows.len()).ok(), Some(1), "{} decodes", case["id"]);
    }
    for case in fixture["refused"].as_array().expect("refused rows") {
        let args = semio_framework_value::DslValue::from(serde_json::json!({ "operations": [case["row"].clone()] }));
        assert!(operations_from_action(&args).is_err(), "{} is refused", case["id"]);
    }
    assert_eq!(flow::dag::DAG_GRAPH_EDIT_CAPACITY, semio_framework_tool_machine::NODE_GRAPH_EDIT_MAX_ROWS, "a host journal never holds more rows than one dispatch admits");
}

fn flow_node(id: &str, kind: &str, params: &[(&str, &str)], x: f64) -> semio_s_artifact_stdio_semio_flow::schema::snapshot::FlowNode {
    use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowNode, FlowParam};
    let params = params.iter().map(|(key, value)| FlowParam { key: (*key).into(), value: (*value).into() }).collect();
    FlowNode { id: id.into(), kind: kind.into(), label: id.into(), params, position: semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2 { x, y: 0.0 } }
}

fn flow_edge(id: &str, from: &str, to: &str) -> semio_s_artifact_stdio_semio_flow::schema::snapshot::FlowEdge {
    use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge, PortRef};
    FlowEdge { id: id.into(), from: PortRef { node: from.into(), port: "out".into() }, to: PortRef { node: to.into(), port: "in".into() }, kind: "data".into() }
}

/// 🧮️ `leaves` folded over `base` exactly as the content child's store folds them; every leaf lands without a message.
fn fold_leaves(base: &SemioFlowSnapshot, leaves: &[semio_s_artifact_stdio_semio_flow::schema::mutations::SemioFlowMutation]) -> SemioFlowSnapshot {
    use semio_s_artifact_stdio_semio_flow::schema::mutations::SemioFlowMutation;
    leaves.iter().fold(base.clone(), |state, leaf| {
        let (diff, messages) = <SemioFlowMutation as protocol::ColdMutation<SemioFlowSnapshot>>::diff(leaf, &state).into_parts();
        assert!(messages.is_empty(), "{leaf:?}: {messages:?}");
        protocol::apply_diff_cold(&diff, &state).unwrap_or_else(|error| panic!("{leaf:?}: {error:?}"))
    })
}

/// 🔤️ `snapshot` with nodes, edges and params sorted by id/key — the identity an id-keyed edit preserves.
fn by_id(mut snapshot: SemioFlowSnapshot) -> SemioFlowSnapshot {
    snapshot.nodes.sort_by(|a, b| a.id.cmp(&b.id));
    snapshot.edges.sort_by(|a, b| a.id.cmp(&b.id));
    snapshot.nodes.iter_mut().for_each(|node| node.params.sort_by(|a, b| a.key.cmp(&b.key)));
    snapshot
}

/// ⚖️ LAW (design §12, §20.3): every graph gesture is the concrete leaf kinds its rule names — folding them reproduces the gesture's working content by id, no leaf ever dangles.
#[test]
fn graph_gestures_land_as_the_concrete_leaves_their_rules_name() {
    use crate::editor::flow::edit_rules::ContentEdit;
    let base = SemioFlowSnapshot { nodes: vec![flow_node("a", "inputSlider", &[("value", "1"), ("min", "0")], 0.0), flow_node("b", "math.add", &[], 100.0), flow_node("c", "outputPreview", &[], 200.0)], edges: vec![flow_edge("e1", "a", "b"), flow_edge("e2", "b", "c")], ..SemioFlowSnapshot::default() };
    let kinds = |leaves: &[semio_s_artifact_stdio_semio_flow::schema::mutations::SemioFlowMutation]| -> Vec<String> { leaves.iter().map(|leaf| protocol::OpText::print_op(leaf).split(' ').next().unwrap_or_default().to_string()).collect() };
    let check = |what: &str, edit: ContentEdit, expected: Vec<&str>| {
        assert_eq!(kinds(&edit.leaves), expected, "{what}");
        assert_eq!(by_id(fold_leaves(&base, &edit.leaves)), by_id(edit.content.clone()), "{what}");
    };
    let mut deleted = ContentEdit::new(base.clone());
    assert!(deleted.remove(&["b".to_string()], &[]));
    check("delete a node with its wires", deleted, vec!["remove-edge", "remove-edge", "remove-node"]);
    let mut renamed = ContentEdit::new(base.clone());
    assert!(renamed.rename_node("b", "sum"));
    assert!(!renamed.rename_node("a", "c") && !renamed.rename_node("a", "") && !renamed.rename_node("absent", "x"));
    check("rename a wired node", renamed, vec!["insert-node", "set-edge-endpoints", "set-edge-endpoints", "remove-node"]);
    let mut laid_out = ContentEdit::new(base.clone());
    assert!(laid_out.set_position("a", 40.0, 0.0) && !laid_out.set_position("a", 40.0, 0.0) && !laid_out.set_position("absent", 1.0, 1.0));
    check("lay a node out", laid_out, vec!["set-node-position"]);
    let mut connected = ContentEdit::new(base.clone());
    connected.connect(flow_edge("e3", "a", "c"));
    connected.connect(flow_edge("e4", "b", "c"));
    check("connect, replacing the wire entering the same port", connected, vec!["remove-edge", "insert-edge", "remove-edge", "insert-edge"]);
    let mut disconnected = ContentEdit::new(base.clone());
    assert!(disconnected.remove_edge("e1") && !disconnected.remove_edge("e1"));
    check("disconnect", disconnected, vec!["remove-edge"]);
}

//#endregion 🔖️IntentRows

async fn level_dispatch(app: &mut FlowAppFixture, path: &[&str], row: &serde_json::Value) -> bool {
    let mut args = serde_json::json!({ "operations": [row] });
    if !path.is_empty() {
        args["path"] = serde_json::json!(path);
    }
    let args = semio_framework_value::DslValue::from(args);
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "nodeGraphEdit", Some(args), &meta("flow-cluster-level"), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.is_ok();
    admitted && settle_registered_typed_operation(&mut app.0, meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.is_ok()
}

fn cluster_body(content: &SemioFlowSnapshot, id: &str) -> (Vec<String>, Vec<[String; 4]>) {
    let node = content.nodes.iter().find(|node| node.id == id).expect("the cluster node");
    let cluster = semio_s_artifact_flow_flow_schema::widget_from_node(node);
    let params = semio_s_artifact_flow_flow_schema::widget_params(&cluster);
    cluster.retire_cold();
    let tree: serde_json::Value = serde_json::from_str(&params.iter().find(|param| param.key == "tree").expect("the cluster body").value).expect("body JSON");
    let text = |value: &serde_json::Value| value.as_str().unwrap_or_default().to_string();
    let mut neurons: Vec<String> = tree["neurons"].as_array().unwrap().iter().map(|neuron| text(&neuron["id"])).collect();
    let mut wires: Vec<[String; 4]> = tree["synapses"].as_array().unwrap().iter().map(|wire| [text(&wire["from"]), text(&wire["fromPort"]), text(&wire["to"]), text(&wire["toPort"])]).collect();
    neurons.sort();
    wires.sort();
    (neurons, wires)
}

/// 🪜️ Every row of an opened cluster edits its body as one undo step, and undo at the top level takes it back.
#[semio_framework_async_macros::async_test]
async fn rows_with_a_path_edit_the_cluster_body_one_undo_step_each() {
    use semio_plugin::artifact_app_laws::settle_history_verb;
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧫️cluster-level/🔣️.json")).expect("the cluster level corpus");
    let mut app = flow_app_with_registry().await;
    assert!(level_dispatch(&mut app, &[], &serde_json::json!({ "operation": "makeCluster", "nodeIds": corpus["group"], "name": "Sum" })).await);
    let id = content_snapshot(&app).await.nodes.iter().find(|node| node.kind == "cluster").expect("the grouped cluster").id.clone();
    let mut states = vec![cluster_body(&content_snapshot(&app).await, &id)];
    let names = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|name| name.as_str().unwrap().to_string()).collect::<Vec<_>>();
    let drawn = |value: &serde_json::Value| value.as_array().unwrap().iter().map(|wire| [0, 1, 2, 3].map(|at| wire[at].as_str().unwrap().to_string())).collect::<Vec<_>>();
    for step in corpus["steps"].as_array().unwrap() {
        let rows = member_rows(&mut app).await.len();
        let mut row = step["row"].clone();
        if let Some(input) = cluster_body(&content_snapshot(&app).await, &id).0.iter().find(|name| name.starts_with("__in_1")) {
            if row["sourceNodeId"] == "__in_1" {
                row["sourceNodeId"] = serde_json::json!(input);
            }
        }
        assert!(level_dispatch(&mut app, &[&id], &row).await, "{}", step["id"]);
        let (mut body, wired) = cluster_body(&content_snapshot(&app).await, &id);
        let untagged = |name: &String| name.strip_prefix("__in_1_").map_or_else(|| name.clone(), |_| "__in_1".to_string());
        body = body.iter().map(untagged).collect();
        body.sort();
        let mut wired: Vec<[String; 4]> = wired.iter().map(|wire| [untagged(&wire[0]), wire[1].clone(), untagged(&wire[2]), wire[3].clone()]).collect();
        wired.sort();
        let (mut neurons, mut wires) = (names(&step["neurons"]), drawn(&step["wires"]));
        neurons.sort();
        wires.sort();
        assert_eq!((body, wired), (neurons, wires), "{}", step["id"]);
        assert_eq!(member_rows(&mut app).await.len(), rows + 1, "{}", step["id"]);
        states.push(cluster_body(&content_snapshot(&app).await, &id));
    }
    for case in corpus["refused"].as_array().unwrap() {
        let _ = level_dispatch(&mut app, &[&id], &case["row"]).await;
        assert_eq!(cluster_body(&content_snapshot(&app).await, &id), *states.last().unwrap(), "{}", case["id"]);
    }
    let copy = crate::editor::flow::edit_rules::clipboard_text(&crate::editor::flow::edit_rules::copy_nodes(&content_snapshot(&app).await, std::slice::from_ref(&id)).expect("a copy of the cluster"));
    let _ = level_dispatch(&mut app, &[&id], &serde_json::json!({ "operation": "paste", "text": copy, "x": 0.0, "y": 0.0 })).await;
    assert_eq!(cluster_body(&content_snapshot(&app).await, &id), *states.last().unwrap(), "a cluster cannot contain itself");
    for expected in states.iter().rev().skip(1) {
        settle_history_verb(&mut app.0, "undo", meta("local").instance_id, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
        assert_eq!(cluster_body(&content_snapshot(&app).await, &id), *expected);
    }
}

/// 📐️ A duplicated or pasted node settles by its real footprint: no two nodes of the canvas overlap, and the whole placement is one history row.
#[semio_framework_async_macros::async_test]
async fn duplicated_nodes_never_overlap() {
    let mut app = flow_app_with_registry().await;
    for _ in 0..3 {
        let rows = member_rows(&mut app).await.len();
        assert!(level_dispatch(&mut app, &[], &serde_json::json!({ "operation": "duplicate", "nodeIds": ["add", "slider"] })).await);
        assert_eq!(member_rows(&mut app).await.len(), rows + 1);
    }
    let host = published_host_snapshot(&mut app).await;
    let parsed: semio_framework_artifact_flow_flow::FlowHostSnapshot = semio_framework_pack_json::from_json_str(&host.to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("a host snapshot");
    let dag = flow::FlowHost::project_registered_dag_snapshot(&parsed);
    let boxes: Vec<(&str, f64, f64, f64, f64)> = dag.nodes.iter().map(|node| (node.id.as_str(), node.x, node.y, node.width, node.height)).collect();
    for (at, one) in boxes.iter().enumerate() {
        for other in &boxes[at + 1..] {
            assert!((one.1 - other.1).abs() >= (one.3 + other.3) / 2.0 || (one.2 - other.2).abs() >= (one.4 + other.4) / 2.0, "{one:?} covers {other:?}");
        }
    }
    parsed.retire_cold();
}

/// 🔀️ Two replicas edit one cluster at once: every edit of a different inner thing survives in either order, and the same field takes the later write.
#[test]
fn concurrent_inner_edits_of_one_cluster_both_stay() {
    use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge, FlowNode, FlowParam, PortRef};
    let corpus: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🧫️cluster-replicas/🔣️.json")).expect("the replica corpus");
    let text = |value: &serde_json::Value| value.as_str().unwrap().to_string();
    let apply = |edit: &mut ContentEdit, op: &serde_json::Value| {
        if let Some(set) = op.get("set") {
            edit.set_param(&text(&set[0]), &text(&set[1]), &text(&set[2]));
        } else if let Some(moved) = op.get("move") {
            edit.set_position(&text(&moved[0]), moved[1].as_f64().unwrap(), moved[2].as_f64().unwrap());
        } else if let Some(removed) = op.get("remove") {
            edit.remove(&[text(removed)], &[]);
        } else if let Some(added) = op.get("add") {
            edit.insert_node(FlowNode { id: text(&added[0]), kind: "neuron".into(), label: "neuron".into(), params: Vec::new(), position: Default::default() });
            edit.set_param(&text(&added[0]), "neuronKind", &text(&added[1]));
        } else if let Some(end) = op.get("port") {
            let params = serde_json::json!({ "channel": text(&end[2]), "operators": "dictionary" }).to_string();
            edit.insert_node(FlowNode { id: text(&end[0]), kind: "neuron".into(), label: "neuron".into(), params: Vec::new(), position: Default::default() });
            edit.set_param(&text(&end[0]), "neuronKind", &text(&end[1]));
            edit.set_param(&text(&end[0]), "params", &params);
        } else if let Some(wire) = op.get("wire") {
            edit.connect(FlowEdge { id: text(&wire[0]), from: PortRef { node: text(&wire[1]), port: text(&wire[2]) }, to: PortRef { node: text(&wire[3]), port: text(&wire[4]) }, kind: "data".into() });
        }
    };
    let param = |key: &str, value: String| FlowParam { key: key.into(), value };
    let cluster = || FlowNode { id: "cluster_1".into(), kind: "cluster".into(), label: "cluster".into(), params: vec![param("name", "Sum".into()), param("tree", corpus["cluster"]["tree"].to_string())], position: Default::default() };
    let body_of = |node: &FlowNode| {
        let widget = semio_s_artifact_flow_flow_schema::widget_from_node(node);
        let body = semio_s_artifact_flow_flow_schema::cluster_body(&widget).expect("a cluster");
        widget.retire_cold();
        body
    };
    let body = body_of(&cluster());
    for case in corpus["cases"].as_array().unwrap() {
        for order in [["left", "right"], ["right", "left"]] {
            let mut shared = ContentEdit::new(SemioFlowSnapshot { schema: body.schema.clone(), nodes: vec![cluster()], edges: Vec::new() });
            for side in order {
                let mut replica = ContentEdit::new(body.clone());
                case[side].as_array().unwrap().iter().for_each(|op| apply(&mut replica, op));
                for (key, value) in semio_s_artifact_flow_flow_schema::cluster_overlay_entries(&body, &replica.content) {
                    shared.set_param("cluster_1", &key, &value);
                }
            }
            let merged = body_of(&shared.content.nodes[0]);
            let expected = if order[1] == "right" { &case["expected"] } else { case.get("reversed").unwrap_or(&case["expected"]) };
            let mut nodes: Vec<String> = merged.nodes.iter().map(|node| node.id.clone()).collect();
            nodes.sort();
            assert_eq!(serde_json::json!(nodes), expected["nodes"], "{}", case["id"]);
            for at in expected["at"].as_array().unwrap() {
                assert_eq!(node_position(&merged, &text(&at[0])), (at[1].as_f64().unwrap(), at[2].as_f64().unwrap()), "{}", case["id"]);
            }
            for field in expected["fields"].as_array().unwrap() {
                let node = merged.nodes.iter().find(|node| node.id == text(&field[0])).unwrap();
                assert_eq!(node.params.iter().find(|held| held.key == text(&field[1])).map(|held| held.value.clone()), Some(text(&field[2])), "{}", case["id"]);
            }
            let mut wires: Vec<[String; 4]> = merged.edges.iter().map(|edge| [edge.from.node.clone(), edge.from.port.clone(), edge.to.node.clone(), edge.to.port.clone()]).collect();
            wires.sort();
            assert_eq!(serde_json::json!(wires), expected["wires"], "{}", case["id"]);
            for channel in expected["channels"].as_array().into_iter().flatten() {
                let node = merged.nodes.iter().find(|node| node.id == text(&channel[0])).unwrap();
                let params: serde_json::Value = serde_json::from_str(&node.params.iter().find(|held| held.key == "params").expect("the port's parameters").value).unwrap();
                assert_eq!(params["channel"], channel[1], "{}", case["id"]);
            }
        }
    }
}

/// 🪪️ Two replicas adding the same operator inside a cluster at once add two nodes: their ids carry the identity of the command that added them.
#[test]
fn two_replicas_adding_at_once_add_two_nodes() {
    use semio_s_artifact_stdio_semio_flow::schema::snapshot::FlowNode;
    let before = SemioFlowSnapshot { schema: "stdio.semio.flow".into(), nodes: Vec::new(), edges: Vec::new() };
    let added = |seed: &str| {
        let mut edit = ContentEdit::new(before.clone());
        edit.insert_node(FlowNode { id: "add".into(), kind: "neuron".into(), label: "neuron".into(), params: Vec::new(), position: Default::default() });
        edit.replica_unique(&before, seed);
        edit.content
    };
    let (one, two, again) = (added("replica-1/command-1"), added("replica-2/command-1"), added("replica-1/command-1"));
    assert_ne!(one.nodes[0].id, two.nodes[0].id);
    assert_eq!(one, again, "a replayed command names the same node");
    let keys = |after: &SemioFlowSnapshot| semio_s_artifact_flow_flow_schema::cluster_overlay_entries(&before, after).into_iter().map(|entry| entry.0).collect::<Vec<_>>();
    assert!(keys(&one).iter().all(|key| !keys(&two).contains(key)), "no overlay param is shared");
}
