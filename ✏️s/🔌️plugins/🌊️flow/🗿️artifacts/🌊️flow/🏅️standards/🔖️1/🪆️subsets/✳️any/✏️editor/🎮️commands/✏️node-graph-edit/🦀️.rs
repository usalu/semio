//! 🕸️ 🎯️ Flow play app commands command — `node-graph-edit`.

use flow::FlowHostClusters as _;
use flow::FlowHostGhostWidgets as _;
use flow::FlowHostPorts as _;
use flow::FlowHostScreenPointer as _;
use crate::editor::flow::modes::edit::tools::drag::flow_drag_tool_emit;
use crate::editor::flow::commands::patch_flow_widgets::{apply_disabled_field, widget_field_leaf};
use semio_framework_tool_machine::{node_graph_edit_rows, NodeDragRecord, NodeGraphAuthoringRow, NodeGraphEditRow, NodePortSide};
use crate::editor::flow::modes::edit::windows::main::config::FlowMainWindowConfig;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use crate::editor::flow::calls::{self, call_node, called_function};
use crate::editor::flow::cluster_ports::{apply_cluster_field, is_cluster_field};
use crate::editor::flow::edit_rules::{copy_nodes, free_node_id, ContentEdit};
use semio_s_artifact_stdio_semio_flow::schema::snapshot::{FlowEdge, FlowNode, PortRef};
use semio_framework_artifact_flow_flow::{Widget, WidgetLayout};
use flow::neural::{Atom, Dictionary, Value as NeuralValue, INPUT_KIND, OUTPUT_KIND};
use crate::editor::flow::host::{apply_canvas_options, flow_content_leaves_emit, seed_host_catalogue, sync_host_selection_domains};
use crate::editor::flow::editor_vocabulary::FLOW_GRAPH_OPERATION_RAW_BYTES;
use crate::{FlowMutation, FlowSnapshot};
use flow::{neural::ColdRetire, FlowEvalSession};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_stdio_semio_flow::schema::mutations::SemioFlowMutation;
use semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot;
use semio_s_artifact_flow_flow_schema::{annotation_param_admits, frame_members, is_annotation_node, FLOW_FRAME_KIND};

#[path = "📋️templates/🦀️.rs"]
mod templates;
#[path = "🗒️canvas-items/🦀️.rs"]
pub mod canvas_items;

//#region 🔖️FlowNodeGraphEditOp
/// 🎯️ One batched edit inside a `FlowCommand::NodeGraphEdit`/`SpotlightCommit`, closed over the exact
/// operation rows published by the shared NodeGraph renderer (design §13.3): every row names its entities by id, and no
/// row carries a whole fixture.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum)]
#[derive(semio_framework_value::RetireOwned)]
pub enum FlowNodeGraphEditOp {
    #[dsl(key = "delete")]
    Delete { node_ids: Vec<String>, synapse_ids: Vec<String> },
    #[dsl(key = "insert-port")]
    InsertPort { node_id: String, side: String, index: u32 },
    #[dsl(key = "connect")]
    Connect { source_node_id: String, source_port_id: String, target_node_id: String, target_port_id: String },
    #[dsl(key = "disconnect")]
    Disconnect { synapse_id: String },
    #[dsl(key = "move")]
    Move { gesture_id: String, node_ids: Vec<String>, dx: f64, dy: f64 },
    #[dsl(key = "set-slider")]
    SetSlider { widget_id: String, value: f64 },
    #[dsl(key = "paste")]
    Paste { text: String, x: f64, y: f64 },
    #[dsl(key = "duplicate")]
    Duplicate { node_ids: Vec<String> },
    #[dsl(key = "make-cluster")]
    MakeCluster { node_ids: Vec<String>, name: String },
    #[dsl(key = "dissolve-cluster")]
    DissolveCluster { node_id: String },
    #[dsl(key = "rename-cluster")]
    RenameCluster { node_id: String, name: String },
    #[dsl(key = "set-node-param")]
    SetNodeParam { node_id: String, key: String, value_json: String },
    #[dsl(key = "reconnect")]
    Reconnect { synapse_id: String, source_node_id: String, source_port_id: String, target_node_id: String, target_port_id: String },
    #[dsl(key = "level")]
    Level { path: Vec<String> },
    #[dsl(key = "insert")]
    Insert { kind: String, neuron_kind: String, x: f64, y: f64 },
    #[dsl(key = "insert-wired")]
    InsertWired { neuron_kind: String, x: f64, y: f64, node_id: String, port_id: String, from_output: bool, new_port_id: String },
    #[dsl(key = "move-frame")]
    MoveFrame { gesture_id: String, node_id: String, dx: f64, dy: f64 },
}

impl From<NodeGraphEditRow> for FlowNodeGraphEditOp {
    fn from(row: NodeGraphEditRow) -> Self {
        match row {
            NodeGraphEditRow::Connect { source_node_id, source_port_id, target_node_id, target_port_id } => Self::Connect { source_node_id, source_port_id, target_node_id, target_port_id },
            NodeGraphEditRow::Disconnect { synapse_id } => Self::Disconnect { synapse_id },
            NodeGraphEditRow::Move(NodeDragRecord { gesture_id, node_ids, dx, dy }) => Self::Move { gesture_id, node_ids, dx, dy },
            NodeGraphEditRow::SetSlider { widget_id, value } => Self::SetSlider { widget_id, value },
            NodeGraphEditRow::InsertPort { node_id, side, index } => Self::InsertPort { node_id, side: if side == NodePortSide::Input { "input" } else { "output" }.into(), index },
            NodeGraphEditRow::Delete { node_ids, synapse_ids } => Self::Delete { node_ids, synapse_ids },
            NodeGraphEditRow::Author(row) => match row {
                NodeGraphAuthoringRow::Paste { text, x, y } => Self::Paste { text, x, y },
                NodeGraphAuthoringRow::Duplicate { node_ids } => Self::Duplicate { node_ids },
                NodeGraphAuthoringRow::MakeCluster { node_ids, name } => Self::MakeCluster { node_ids, name },
                NodeGraphAuthoringRow::DissolveCluster { node_id } => Self::DissolveCluster { node_id },
                NodeGraphAuthoringRow::RenameCluster { node_id, name } => Self::RenameCluster { node_id, name },
                NodeGraphAuthoringRow::SetNodeParam { node_id, key, value } => Self::SetNodeParam { node_id, key, value_json: semio_framework_pack_json::to_json_string(&value) },
                NodeGraphAuthoringRow::Reconnect { synapse_id, source_node_id, source_port_id, target_node_id, target_port_id } => Self::Reconnect { synapse_id, source_node_id, source_port_id, target_node_id, target_port_id },
                NodeGraphAuthoringRow::Insert { kind, neuron_kind, x, y } => Self::Insert { kind, neuron_kind, x, y },
                NodeGraphAuthoringRow::InsertWired { neuron_kind, x, y, node_id, port_id, from_output, new_port_id } => Self::InsertWired { neuron_kind, x, y, node_id, port_id, from_output, new_port_id },
                NodeGraphAuthoringRow::MoveFrame { gesture_id, node_id, dx, dy } => Self::MoveFrame { gesture_id, node_id, dx, dy },
            },
        }
    }
}

/// 🧾 Decodes the renderer's rows through the ONE node-graph edit decoder every guest shares
/// (`semio_framework_tool_machine::node_graph_edit_rows`, design §13.3), within the retained route's wire authority. Every
/// row must decode or the entire batch is refused before a retained operation is admitted.
pub fn operations_from_action(args: &semio_framework_value::DslValue) -> Result<Vec<FlowNodeGraphEditOp>, Fault> {
    if semio_framework_pack_json::to_json_string(args).len() > FLOW_GRAPH_OPERATION_RAW_BYTES {
        return Err(Fault::from(format!("nodeGraphEdit arguments exceed the {FLOW_GRAPH_OPERATION_RAW_BYTES}-byte wire authority")));
    }
    let rows = node_graph_edit_rows(args).map_err(|reason| Fault::from(format!("nodeGraphEdit refusal: {reason}")))?;
    let path = semio_framework_tool_machine::node_graph_edit_path(args).map_err(Fault::from)?;
    Ok((!path.is_empty()).then_some(FlowNodeGraphEditOp::Level { path }).into_iter().chain(rows.into_iter().map(FlowNodeGraphEditOp::from)).collect())
}
//#endregion 🔖️FlowNodeGraphEditOp

//#region 🔖️Insertion
/// 🪢️ Adds one `neuron_kind` operator at `position` and wires its `new_port` to `end`, the port a wire drag started at; `from_output` says that port is an output.
fn insert_wired(host: &mut flow::FlowHost, edit: &mut ContentEdit, neuron_kind: &str, position: (f64, f64), end: (&str, &str), from_output: bool, new_port: &str) -> Result<(), Fault> {
    let refuse = |reason: String| Fault::from(format!("nodeGraphEdit insertWired refusal: {reason}"));
    let descriptor = semio_framework_value::DslValue::object([("kind".to_string(), semio_framework_value::DslValue::String("neuron".into())), ("neuronKind".to_string(), semio_framework_value::DslValue::String(neuron_kind.into()))]);
    let id = host.add_widget(&semio_framework_pack_json::to_json_string(&descriptor), position.0, position.1).map_err(|error| refuse(error.to_string()))?;
    let widget = host.host_snapshot.widgets.iter().find(|widget| crate::schema::widget_id(widget) == id).ok_or_else(|| refuse("the host added no operator".into()))?;
    edit.insert_node(crate::flow_content_node_from_working(widget, host.host_snapshot.layout.get(&id)));
    let (from, to) = if from_output { (end, (id.as_str(), new_port)) } else { ((id.as_str(), new_port), end) };
    let synapse = host.connect_ports(from.0, from.1, to.0, to.1).map_err(|error| refuse(error.to_string()))?;
    edit.connect(FlowEdge { id: synapse, from: PortRef { node: from.0.into(), port: from.1.into() }, to: PortRef { node: to.0.into(), port: to.1.into() }, kind: "data".into() });
    Ok(())
}
//#endregion 🔖️Insertion

//#region 🔖️Clusters
/// 🗜️ Groups `node_ids` into one cluster through the working host, which derives the cluster's ports from the wires that cross the selection, and lands the host's result as
/// leaves: the grouped nodes and their wires removed, the cluster inserted, its outer wires drawn again under their ids. Output nodes of the selection stay outside and are fed from the cluster's outputs;
/// cluster nodes cannot be grouped.
fn make_cluster(host: &mut flow::FlowHost, edit: &mut ContentEdit, node_ids: &[String], name: &str) -> Result<(), Fault> {
    let refuse = |reason: String| Fault::from(format!("nodeGraphEdit makeCluster refusal: {reason}"));
    if let Some(node) = edit.content.nodes.iter().find(|node| node_ids.contains(&node.id) && node.kind == "cluster") {
        return Err(refuse(format!("{:?} is a cluster and cannot be grouped", node.id)));
    }
    let outside = |id: &String| edit.content.nodes.iter().any(|node| node.id == *id && matches!(node.kind.as_str(), "outputPreview" | "outputAction" | "outputExport"));
    let grouped: Vec<String> = node_ids.iter().filter(|id| !outside(id)).cloned().collect();
    let cluster_id = host.collapse_selection(&grouped).map_err(|error| refuse(error.to_string()))?;
    let widget = host.host_snapshot.widgets.iter().find(|widget| crate::schema::widget_id(widget) == cluster_id).ok_or_else(|| refuse("the host made no cluster".into()))?;
    let mut node = crate::flow_content_node_from_working(widget, host.host_snapshot.layout.get(&cluster_id));
    if !name.is_empty() {
        for param in node.params.iter_mut().filter(|param| param.key == "name") {
            param.value = name.to_string();
        }
    }
    edit.remove(&grouped, &[]);
    edit.insert_node(node);
    for synapse in host.host_snapshot.synapses.iter().filter(|synapse| synapse.from == cluster_id || synapse.to == cluster_id) {
        edit.connect(FlowEdge { id: synapse.id.clone(), from: PortRef { node: synapse.from.clone(), port: synapse.from_port.clone() }, to: PortRef { node: synapse.to.clone(), port: synapse.to_port.clone() }, kind: "data".into() });
    }
    Ok(())
}

/// 💥️ Takes the cluster `node_id` apart through the working host and lands its result as leaves. A restored node gets its id inside the cluster back when that is free.
fn dissolve_cluster(host: &mut flow::FlowHost, edit: &mut ContentEdit, node_id: &str) -> Result<(), Fault> {
    let refuse = |reason: String| Fault::from(format!("nodeGraphEdit dissolveCluster refusal: {reason}"));
    host.explode_cluster(node_id).map_err(|error| refuse(error.to_string()))?;
    edit.remove(&[node_id.to_string()], &[]);
    let prefix = format!("{node_id}/");
    let mut renamed: Vec<(String, String)> = Vec::new();
    for widget in &host.host_snapshot.widgets {
        let held = crate::schema::widget_id(widget);
        let Some(inner) = held.strip_prefix(&prefix) else { continue };
        let id = free_node_id(inner, |candidate| edit.content.nodes.iter().any(|node| node.id == candidate) || renamed.iter().any(|(_, new)| new == candidate));
        let mut node = crate::flow_content_node_from_working(widget, host.host_snapshot.layout.get(held));
        node.id = id.clone();
        renamed.push((held.to_string(), id));
        edit.insert_node(node);
    }
    let port = |node: &str, port: &str| PortRef { node: renamed.iter().find(|(old, _)| old == node).map_or_else(|| node.to_string(), |(_, new)| new.clone()), port: port.to_string() };
    let touched: Vec<_> = host.host_snapshot.synapses.iter().filter(|synapse| renamed.iter().any(|(old, _)| *old == synapse.from || *old == synapse.to)).collect();
    for synapse in touched {
        edit.connect(FlowEdge { id: synapse.id.clone(), from: port(&synapse.from, &synapse.from_port), to: port(&synapse.to, &synapse.to_port), kind: "data".into() });
    }
    Ok(())
}
//#endregion 🔖️Clusters

//#region 🔖️ClusterBody
const CYCLE_REFUSAL: &str = "nodeGraphEdit refusal: A cluster cannot contain itself. / Ein Cluster kann sich nicht selbst enthalten.";

fn level_refusal(reason: impl std::fmt::Display) -> Fault {
    Fault::from(format!("nodeGraphEdit cluster level refusal: {reason}"))
}

fn param<'a>(node: &'a FlowNode, key: &str) -> &'a str {
    node.params.iter().find(|param| param.key == key).map_or("", |param| param.value.as_str())
}

fn boundary<'a>(content: &'a SemioFlowSnapshot, id: &str) -> Option<&'a str> {
    content.nodes.iter().find(|node| node.id == id && node.kind == "neuron").map(|node| param(node, "neuronKind")).filter(|kind| *kind == INPUT_KIND || *kind == OUTPUT_KIND)
}

/// 🔗️ The wire between two ports; a cluster's own input or output has one unnamed port, is wired in one direction only and is no operator the host knows.
fn boundary_wire(content: &SemioFlowSnapshot, from: (&str, &str), to: (&str, &str)) -> Result<Option<(PortRef, PortRef)>, Fault> {
    let (source, target) = (boundary(content, from.0), boundary(content, to.0));
    if source.is_none() && target.is_none() {
        return Ok(None);
    }
    if source == Some(OUTPUT_KIND) || target == Some(INPUT_KIND) || from.0 == to.0 {
        return Err(level_refusal("a cluster input only feeds wires and a cluster output only takes them"));
    }
    let end = |(node, port): (&str, &str), own: Option<&str>| PortRef { node: node.into(), port: if own.is_some() { String::new() } else { port.into() } };
    Ok(Some((end(from, source), end(to, target))))
}

/// 🚫️ A copy without any cluster input or output: those are added one by one under their own channel names, never copied.
pub fn without_boundaries(mut fragment: SemioFlowSnapshot) -> SemioFlowSnapshot {
    let ends: Vec<String> = fragment.nodes.iter().filter(|node| boundary(&fragment, &node.id).is_some()).map(|node| node.id.clone()).collect();
    fragment.nodes.retain(|node| !ends.contains(&node.id));
    fragment.edges.retain(|edge| !ends.contains(&edge.from.node) && !ends.contains(&edge.to.node));
    fragment
}

fn connect(host: &mut flow::FlowHost, edit: &mut ContentEdit, from: (&str, &str), to: (&str, &str)) -> Result<(), Fault> {
    let (id, source, target) = match boundary_wire(&edit.content, from, to)? {
        Some((source, target)) => {
            let id = (1u64..).map(|serial| format!("s{serial}")).find(|candidate| edit.content.edges.iter().all(|edge| edge.id != *candidate)).unwrap_or_default();
            (id, source, target)
        }
        None => {
            let id = host.connect_ports(from.0, from.1, to.0, to.1).map_err(|error| Fault::from(format!("nodeGraphEdit connect refusal: {error}")))?;
            (id, PortRef { node: from.0.into(), port: from.1.into() }, PortRef { node: to.0.into(), port: to.1.into() })
        }
    };
    edit.connect(FlowEdge { id, from: source, to: target, kind: "data".into() });
    Ok(())
}

fn reconnect(host: &mut flow::FlowHost, edit: &mut ContentEdit, synapse_id: &str, from: (&str, &str), to: (&str, &str)) -> Result<(), Fault> {
    if let Some((source, target)) = boundary_wire(&edit.content, from, to)? {
        edit.reconnect(synapse_id, source, target);
        return Ok(());
    }
    let refuse = |error: flow::FlowCoreError| Fault::from(format!("nodeGraphEdit reconnect refusal: {error}"));
    host.disconnect(synapse_id).map_err(refuse)?;
    host.connect_ports(from.0, from.1, to.0, to.1).map_err(refuse)?;
    edit.reconnect(synapse_id, PortRef { node: from.0.into(), port: from.1.into() }, PortRef { node: to.0.into(), port: to.1.into() });
    Ok(())
}

/// ➕️ Adds one node at `position`: an operator or a source, or inside a cluster also one of the cluster's own inputs or outputs under the next free channel name.
fn insert(host: &mut flow::FlowHost, edit: &mut ContentEdit, library: &[semio_framework_artifact_flow_flow::Widget], kind: &str, neuron_kind: &str, position: (f64, f64), inside: bool) -> Result<(), Fault> {
    if kind == "call" {
        let node = call_node(&edit.content, library, neuron_kind, position).map_err(level_refusal)?;
        edit.insert_node(node);
        return Ok(());
    }
    let port = match kind {
        "clusterInput" => Some(("__in_", "input", INPUT_KIND)),
        "clusterOutput" => Some(("__out_", "output", OUTPUT_KIND)),
        _ => None,
    };
    if let Some((id_prefix, channel_prefix, boundary_kind)) = port {
        if !inside {
            return Err(level_refusal("inputs and outputs are added inside a cluster"));
        }
        let serial = (1u64..).find(|serial| edit.content.nodes.iter().all(|node| node.id != format!("{id_prefix}{serial}") && !param(node, "params").contains(&format!("\"{channel_prefix}{serial}\"")))).unwrap_or(1);
        let params = Dictionary::new().insert("channel", NeuralValue::Atom(Atom::String(format!("{channel_prefix}{serial}")))).insert("operators", NeuralValue::Atom(Atom::String("dictionary".into())));
        let widget = Widget::Neuron { id: format!("{id_prefix}{serial}"), neuron_kind: boundary_kind.into(), params, input_ports: Vec::new(), output_ports: Vec::new(), preview: false };
        edit.insert_node(crate::flow_content_node_from_working(&widget, Some(&WidgetLayout { x: position.0, y: position.1 })));
        widget.retire_cold();
        return Ok(());
    }
    if inside && matches!(kind, "outputPreview" | "outputAction" | "outputExport") {
        return Err(level_refusal("an output node cannot live inside a cluster"));
    }
    let mut entries = vec![("kind".to_string(), semio_framework_value::DslValue::String(kind.into()))];
    if !neuron_kind.is_empty() {
        entries.push(("neuronKind".to_string(), semio_framework_value::DslValue::String(neuron_kind.into())));
    }
    let id = host.add_widget(&semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::object(entries)), position.0, position.1).map_err(level_refusal)?;
    let widget = host.host_snapshot.widgets.iter().find(|widget| crate::schema::widget_id(widget) == id).ok_or_else(|| level_refusal("the host added no node"))?;
    edit.insert_node(crate::flow_content_node_from_working(widget, host.host_snapshot.layout.get(&id)));
    Ok(())
}

fn assembled_tree(node: &FlowNode) -> String {
    let widget = semio_s_artifact_flow_flow_schema::widget_from_node(node);
    let tree = semio_s_artifact_flow_flow_schema::widget_params(&widget).into_iter().find(|param| param.key == "tree").map_or_else(String::new, |param| param.value);
    widget.retire_cold();
    tree
}

/// 🔁️ Whether `edit` brought a copy of one of the clusters the body lies in into it. A node that calls one of them is recursion, which the engine bounds.
fn contains_itself(before: &SemioFlowSnapshot, edit: &ContentEdit, ancestors: &[String]) -> bool {
    edit.content.nodes.iter().filter(|node| node.kind == "cluster" && before.nodes.iter().all(|known| known.id != node.id)).any(|node| ancestors.contains(&shape(node)))
}

/// 🫥️ The body of the cluster `node` with the ids of the functions it defines and its own replaced by their places, so a copy reads like its source.
fn shape(node: &FlowNode) -> String {
    let places: Vec<(String, String)> = std::iter::once(node.id.clone()).chain(calls::nested_functions(node)).enumerate().map(|(at, id)| (id, format!("#{at}"))).collect();
    let mut plain = node.clone();
    calls::rename_functions(&mut plain, &places);
    assembled_tree(&plain)
}

/// 🪜️ The overlay params a batch adds to the cluster `path` leads to in `content`, as that cluster keeps them.
fn level_entries(content: &SemioFlowSnapshot, config: &FlowMainWindowConfig, session: &FlowEvalSession, path: &[String], seed: &str, operations: &[FlowNodeGraphEditOp], library: &[semio_framework_artifact_flow_flow::Widget], ancestors: &mut Vec<String>) -> Result<Vec<(String, String)>, Fault> {
    let Some((id, rest)) = path.split_first() else { return Err(level_refusal("the path names no cluster")) };
    let node = content.nodes.iter().find(|node| node.id == *id && node.kind == "cluster").ok_or_else(|| level_refusal(format!("{id:?} is no cluster")))?;
    ancestors.push(shape(node));
    let cluster = semio_s_artifact_flow_flow_schema::widget_from_node(node);
    let body = semio_s_artifact_flow_flow_schema::cluster_body(&cluster);
    cluster.retire_cold();
    let body = body.ok_or_else(|| level_refusal("the path names no cluster"))?;
    if let Some(head) = rest.first() {
        let entries = level_entries(&body, config, session, rest, seed, operations, library, ancestors)?;
        return Ok(entries.into_iter().map(|(key, value)| (semio_s_artifact_flow_flow_schema::nested_overlay_key(head, &key), value)).collect());
    }
    let mut edit = apply_operations(&body, library, config, session, operations, true, seed)?;
    for operation in operations {
        match operation {
            FlowNodeGraphEditOp::Move { node_ids, dx, dy, .. } => {
                for id in node_ids {
                    let Some(at) = edit.content.nodes.iter().find(|node| node.id == *id).map(|node| node.position.clone()) else { continue };
                    edit.set_position(id, at.x + dx, at.y + dy);
                }
            }
            FlowNodeGraphEditOp::SetSlider { widget_id, value } => {
                edit.set_node_value(widget_id, "value", &semio_framework_value::DslValue::float(*value)).map_err(level_refusal)?;
            }
            _ => {}
        }
    }
    if contains_itself(&body, &edit, ancestors) {
        return Err(Fault::from(CYCLE_REFUSAL));
    }
    edit.replica_unique(&body, seed);
    Ok(semio_s_artifact_flow_flow_schema::cluster_overlay_entries(&body, &edit.content))
}
//#endregion 🔖️ClusterBody

//#region 🔖️SharedDispatch
/// 🪪️ The verb a `nodeGraphEdit` release's drag-tool transaction is scoped by.
pub const NODE_GRAPH_EDIT_VERB: &str = "nodeGraphEdit";

/// ✋️ The node-graph gesture records a batch's `move` rows are — the release of a host-previewed drag, in row order.
pub fn node_graph_edit_drags(operations: &[FlowNodeGraphEditOp]) -> Vec<NodeDragRecord> {
    operations
        .iter()
        .filter_map(|operation| match operation {
            FlowNodeGraphEditOp::Move { gesture_id, node_ids, dx, dy } => Some(NodeDragRecord { gesture_id: gesture_id.clone(), node_ids: node_ids.clone(), dx: *dx, dy: *dy }),
            _ => None,
        })
        .collect()
}

/// 🖼️ The drag records of a batch's `moveFrame` rows: each moves its frame with everything `content` says it encloses,
/// so one row and one transaction hold any number of members.
pub fn node_graph_edit_frame_drags(content: &SemioFlowSnapshot, operations: &[FlowNodeGraphEditOp]) -> Vec<NodeDragRecord> {
    operations
        .iter()
        .filter_map(|operation| match operation {
            FlowNodeGraphEditOp::MoveFrame { gesture_id, node_id, dx, dy } => Some(NodeDragRecord { gesture_id: gesture_id.clone(), node_ids: frame_members(content, node_id), dx: *dx, dy: *dy }),
            _ => None,
        })
        .collect()
}

/// 🎚️ The ABSOLUTE `set-node-param` leaves of a batch's `setSlider` rows on `content` (design §13.1: for a slider the intent
/// is the value), in row order: one per row naming a slider whose value it changes. A dragged knob carries its press as the
/// dispatch's own `gesture`/`commit`, so the framework scrub machine keeps every tick provisional and commits the release as
/// ONE child edit (design §12); this never reads a gesture.
pub fn node_graph_edit_slider_leaves(content: &SemioFlowSnapshot, operations: &[FlowNodeGraphEditOp]) -> Vec<SemioFlowMutation> {
    operations
        .iter()
        .filter_map(|operation| match operation {
            FlowNodeGraphEditOp::SetSlider { widget_id, value } => content.nodes.iter().find(|node| node.id == *widget_id).and_then(|node| widget_field_leaf(node, "value", &value.to_string())),
            _ => None,
        })
        .collect()
}

/// 🖥️ A working host over `content` with the window's catalogue and canvas options.
fn working_host(content: &SemioFlowSnapshot, library: &[semio_framework_artifact_flow_flow::Widget], config: &FlowMainWindowConfig, session: &FlowEvalSession) -> flow::FlowHost {
    let (mut widgets, synapses, layout) = crate::working_from_flow_content_snapshot(content);
    semio_framework_artifact_flow_flow::derive_call_contracts_from(&mut widgets, library);
    let live = semio_framework_artifact_flow_flow::FlowHostSnapshot { schema: "flow.host_snapshot".into(), camera: config.camera.clone(), widgets, synapses, layout };
    let mut host = crate::editor::flow::host::host_with_session(live, session);
    seed_host_catalogue(&mut host, &config.catalogue_sections_json);
    apply_canvas_options(&mut host, config);
    host
}

/// 🧲️ Moves the nodes `ids` together off every node their real footprints cover, as `set-node-position` leaves of the gesture in progress.
fn settle(edit: &mut ContentEdit, config: &FlowMainWindowConfig, session: &FlowEvalSession, ids: &[String]) -> Result<(), Fault> {
    let mut host = working_host(&edit.content, &[], config, session);
    let names: Vec<&str> = ids.iter().map(String::as_str).collect();
    let settled = host.settle_widgets(&names);
    let placed: Vec<(&String, f64, f64)> = ids.iter().filter_map(|id| host.host_snapshot.layout.get(id.as_str()).map(|at| (id, at.x, at.y))).collect();
    host.retire_cold().or_else(|refusal|refusal.resolve()).map_err(crate::editor::flow::host::value_fault)?;
    settled.map_err(|error| Fault::from(format!("nodeGraphEdit placement refusal: {error}")))?;
    for (id, x, y) in placed {
        edit.set_position(id, x, y);
    }
    Ok(())
}

/// 🕸️ The ids among `ids` that are part of the graph, so no comment or frame reaches the working host.
fn graph_ids(content: &SemioFlowSnapshot, ids: &[String]) -> Vec<String> {
    ids.iter().filter(|id| !content.nodes.iter().any(|node| node.id == **id && is_annotation_node(node))).cloned().collect()
}

/// 🪜️ `fragment` as the edited level holds it: a cluster's body takes no comments and frames.
fn at_level(mut fragment: SemioFlowSnapshot, inside: bool) -> SemioFlowSnapshot {
    if inside {
        fragment.nodes.retain(|node| !is_annotation_node(node));
    }
    fragment
}

/// 🧲️ Settles pasted graph nodes; a group pasted with its frame stays laid out as it was copied.
fn settle_pasted(edit: &mut ContentEdit, config: &FlowMainWindowConfig, session: &FlowEvalSession, ids: &[String]) -> Result<(), Fault> {
    let framed = edit.content.nodes.iter().any(|node| node.kind == FLOW_FRAME_KIND && ids.contains(&node.id));
    let graph = graph_ids(&edit.content, ids);
    if framed || graph.is_empty() {
        return Ok(());
    }
    settle(edit, config, session, &graph)
}

/// 🗒️ Sets the text, size or colour of a comment or frame.
fn set_annotation_value(edit: &mut ContentEdit, id: &str, key: &str, value: &semio_framework_value::DslValue) -> Result<(), String> {
    let text = value.as_str().map(str::to_string).or_else(|| value.as_f64().filter(|number| number.is_finite()).map(|number| number.to_string())).ok_or_else(|| format!("{key:?} takes a text or a number"))?;
    if key == "text" {
        edit.set_label(id, &text);
    } else if annotation_param_admits(key, &text) {
        edit.set_param(id, key, &text);
    } else {
        return Err(format!("a comment or frame cannot hold {key:?} = {text:?}"));
    }
    Ok(())
}

/// ✏️ The graph rows of one batch applied to `content`; `inside` says the content is a cluster's body. `move` and `setSlider` rows are the caller's.
fn apply_operations(content: &SemioFlowSnapshot, library: &[semio_framework_artifact_flow_flow::Widget], config: &FlowMainWindowConfig, session: &FlowEvalSession, operations: &[FlowNodeGraphEditOp], inside: bool, seed: &str) -> Result<ContentEdit, Fault> {
    let mut host = working_host(content, library, config, session);
    let mut edit = ContentEdit::new(content.clone());
    let edited = (|| {
        for sub_operation in operations {
            match sub_operation {
                FlowNodeGraphEditOp::Delete { node_ids, synapse_ids } => {
                    let graph = graph_ids(&edit.content, node_ids);
                    if !graph.is_empty() || !synapse_ids.is_empty() {
                        sync_host_selection_domains(&mut host, &graph, synapse_ids, &[]);
                        host.delete_selection().map_err(|error| Fault::from(format!("nodeGraphEdit delete refusal: {error}")))?;
                    }
                    edit.remove(node_ids, synapse_ids);
                }
                FlowNodeGraphEditOp::InsertPort { node_id, side, index } => {
                    let index = *index as usize;
                    let input = match side.as_str() {
                        "input" => true,
                        "output" => false,
                        other => return Err(Fault::from(format!("nodeGraphEdit insertPort.side is input or output, not {other:?}"))),
                    };
                    if input { host.add_input_port(node_id, index) } else { host.add_output_port(node_id, index) }.map_err(|error| Fault::from(format!("nodeGraphEdit insertPort refusal: {error}")))?;
                    let ports = host.host_snapshot.widgets.iter().find_map(|widget| match widget {
                        semio_framework_artifact_flow_flow::Widget::Neuron { id, input_ports, output_ports, .. } if id == node_id => Some(if input { input_ports.clone() } else { output_ports.clone() }),
                        _ => None,
                    });
                    edit.insert_port(node_id, input, index, &ports.unwrap_or_default());
                }
                FlowNodeGraphEditOp::Connect { source_node_id, source_port_id, target_node_id, target_port_id } => {
                    connect(&mut host, &mut edit, (source_node_id, source_port_id), (target_node_id, target_port_id))?;
                }
                FlowNodeGraphEditOp::Disconnect { synapse_id } => {
                    host.disconnect(synapse_id).map_err(|error| Fault::from(format!("nodeGraphEdit disconnect refusal: {error}")))?;
                    edit.remove_edge(synapse_id);
                }
                FlowNodeGraphEditOp::Move { .. } | FlowNodeGraphEditOp::MoveFrame { .. } | FlowNodeGraphEditOp::SetSlider { .. } | FlowNodeGraphEditOp::Level { .. } => continue,
                FlowNodeGraphEditOp::Paste { text, x, y } => {
                    let fragment = templates::pasted_fragment(text).ok_or_else(|| Fault::from("nodeGraphEdit paste refusal: the text holds no copied Flow nodes"))?;
                    let ids = edit.paste(&at_level(without_boundaries(fragment), inside), Some((*x, *y)));
                    settle_pasted(&mut edit, config, session, &ids)?;
                }
                FlowNodeGraphEditOp::Duplicate { node_ids } => {
                    let fragment = copy_nodes(&edit.content, node_ids).ok_or_else(|| Fault::from("nodeGraphEdit duplicate refusal: none of the named nodes exists"))?;
                    let ids = edit.paste(&at_level(without_boundaries(fragment), inside), None);
                    settle_pasted(&mut edit, config, session, &ids)?;
                }
                FlowNodeGraphEditOp::MakeCluster { node_ids, name } => {
                    if node_ids.iter().any(|id| boundary(&edit.content, id).is_some()) {
                        return Err(level_refusal("the cluster's own inputs and outputs cannot be grouped"));
                    }
                    let grouped = graph_ids(&edit.content, node_ids);
                    make_cluster(&mut host, &mut edit, &grouped, name)?
                }
                FlowNodeGraphEditOp::DissolveCluster { node_id } => {
                    let before: Vec<String> = edit.content.nodes.iter().map(|node| node.id.clone()).collect();
                    dissolve_cluster(&mut host, &mut edit, node_id)?;
                    let restored: Vec<String> = edit.content.nodes.iter().filter(|node| !before.contains(&node.id)).map(|node| node.id.clone()).collect();
                    settle(&mut edit, config, session, &restored)?;
                }
                FlowNodeGraphEditOp::RenameCluster { node_id, name } => {
                    if !edit.content.nodes.iter().any(|node| node.id == *node_id && node.kind == "cluster") {
                        return Err(Fault::from(format!("nodeGraphEdit renameCluster refusal: {node_id:?} is no cluster")));
                    }
                    edit.set_param(node_id, "name", name);
                }
                FlowNodeGraphEditOp::SetNodeParam { node_id, key, value_json } => {
                    let value: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(value_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| Fault::from(format!("nodeGraphEdit setNodeParam refusal: {error}")))?;
                    let cluster = is_cluster_field(key) && edit.content.nodes.iter().any(|node| node.id == *node_id && node.kind == "cluster");
                    let annotation = edit.content.nodes.iter().any(|node| node.id == *node_id && is_annotation_node(node));
                    if key == "disabled" { apply_disabled_field(&mut edit, node_id, value.as_str().unwrap_or_default()); Ok(()) } else if annotation { set_annotation_value(&mut edit, node_id, key, &value) } else if key == "function" && edit.content.nodes.iter().any(|node| node.id == *node_id && called_function(node).is_some()) { calls::set_function(&mut edit, library, node_id, value.as_str().unwrap_or_default()) } else if cluster { apply_cluster_field(&mut edit, node_id, key, value.as_str().unwrap_or_default(), seed) } else { edit.set_node_value(node_id, key, &value).map(|()| if key == "mode" { calls::reshape(&mut edit, library, node_id) }) }.map_err(|reason| Fault::from(format!("nodeGraphEdit setNodeParam refusal: {reason}")))?;
                }
                FlowNodeGraphEditOp::Reconnect { synapse_id, source_node_id, source_port_id, target_node_id, target_port_id } => {
                    reconnect(&mut host, &mut edit, synapse_id, (source_node_id, source_port_id), (target_node_id, target_port_id))?;
                }
                FlowNodeGraphEditOp::Insert { kind, neuron_kind, x, y } => {
                    insert(&mut host, &mut edit, library, kind, neuron_kind, (*x, *y), inside)?;
                }
                FlowNodeGraphEditOp::InsertWired { neuron_kind, x, y, node_id, port_id, from_output, new_port_id } => {
                    insert_wired(&mut host, &mut edit, neuron_kind, (*x, *y), (node_id, port_id), *from_output, new_port_id)?;
                }
            }
        }
        Ok::<(), Fault>(())
    })();
    host.retire_cold().or_else(|refusal|refusal.resolve()).map_err(crate::editor::flow::host::value_fault)?;
    edited.map(|()| edit)
}

/// 🪜️ The child edit of a batch inside the cluster `path` leads to: overlay params on the top cluster node.
pub fn level_edit_emit(child_id: &str, content: &SemioFlowSnapshot, config: &FlowMainWindowConfig, session: &FlowEvalSession, path: &[String], seed: &str, operations: &[FlowNodeGraphEditOp]) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    let library = calls::library(content);
    let entries = level_entries(content, config, session, path, seed, operations, &library, &mut Vec::new());
    calls::retire_library(library);
    let entries = entries?;
    let mut edit = ContentEdit::new(content.clone());
    for (key, value) in entries {
        edit.set_param(&path[0], &key, &value);
    }
    Ok(flow_content_leaves_emit(child_id, edit.leaves))
}

/// 📖️ The body of the cluster `path` leads to below `content`; the content itself for an empty path.
pub fn level_body(content: &SemioFlowSnapshot, path: &[String]) -> Option<SemioFlowSnapshot> {
    path.iter().try_fold(content.clone(), |body, id| {
        let node = body.nodes.iter().find(|node| node.id == *id && node.kind == "cluster")?;
        let cluster = semio_s_artifact_flow_flow_schema::widget_from_node(node);
        let inner = semio_s_artifact_flow_flow_schema::cluster_body(&cluster);
        cluster.retire_cold();
        inner
    })
}

/// 🕸️ The child edit of one `nodeGraphEdit` batch (design §12, §13.3). At the top level `move` rows never touch the working host: they are a drag's release (the node-graph
/// gesture record), committed through the node-drag machine as relative `drag-nodes` leaves, in ONE tool transaction after whatever the rest of the batch lands, and `setSlider`
/// rows land as absolute `set-node-param` leaves ([`node_graph_edit_slider_leaves`]). Every other row lands as the concrete leaves of its own rule ([`ContentEdit`]) — never a
/// whole-content `set-snapshot`. A batch inside a cluster lands as overlay params on the top cluster node ([`level_entries`]), one edit like any other.
pub fn node_graph_edit_result(doc: &ArtifactView<'_, FlowSnapshot>, config: &FlowMainWindowConfig, session: &FlowEvalSession, operations: &[FlowNodeGraphEditOp]) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    let child_id = &doc.snapshot.content.child_id;
    let content = doc.children.typed_read::<SemioFlowSnapshot>("content", child_id)?;
    let authoring_seed = doc.operation_optional().map_or("", |operation| operation.authoring_seed.as_str());
    if let Some(FlowNodeGraphEditOp::Level { path }) = operations.first() {
        return level_edit_emit(child_id, &content, config, session, path, authoring_seed, operations);
    }
    let mut drags = node_graph_edit_drags(operations);
    drags.extend(node_graph_edit_frame_drags(&content, operations));
    let sliders = node_graph_edit_slider_leaves(&content, operations);
    let library = calls::library(&content);
    let edit = apply_operations(&content, &library, config, session, operations, false, authoring_seed);
    calls::retire_library(library);
    let mut edit = edit?;
    edit.replica_unique(&content, authoring_seed);
    let leaves: Vec<SemioFlowMutation> = edit.leaves.into_iter().chain(sliders).collect();
    if !drags.is_empty() {
        return Ok(flow_drag_tool_emit(child_id, NODE_GRAPH_EDIT_VERB, authoring_seed, &content, leaves, &drags));
    }
    Ok(flow_content_leaves_emit(child_id, leaves))
}
//#endregion 🔖️SharedDispatch

#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[derive(semio_framework_value::RetireOwned)]
pub struct NodeGraphEdit {
    #[dsl(statements)]
    pub operations: Vec<FlowNodeGraphEditOp>,
}

/// 🕸️ The command body: the batch's child edit ([`node_graph_edit_result`]) against the main window's config.
pub fn handle(payload: &NodeGraphEdit, doc: &ArtifactView<'_, FlowSnapshot>, cfg: &ConfigView<'_, NoConfig>, session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    node_graph_edit_result(doc, &crate::editor::flow::modes::edit::windows::main::config::current(cfg), session, &payload.operations)
}

//#region 🧪️Tests

//#endregion 🧪️Tests
