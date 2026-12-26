//! 📜️ Trinity Rewriting app command — `node-graph-edit`. Every row of a `nodeGraphEdit` dispatch becomes the intent leaves of the
//! canvas it was drawn on: the composed `workingGraph` child on the BEFORE canvas, the rule on the left and right canvases.
//! A batch that released a drag commits as ONE tool transaction, so one gesture is one history row.

use crate::standards::v1::subsets::any::schema::operations::apply_rewrite_rule_mutation;
use crate::standards::v1::subsets::any::content::{admit, read, working_child_emit};
use crate::editor::rewriting::commands::rule_edits::refused;
use crate::editor::rewriting::rule_gestures;
use crate::editor::rewriting::rule_views::RuleSide;
use crate::standards::v1::subsets::any::schema::mutations::RewriteRuleMutation;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_plugin::app::ChildContentView;
use semio_plugin::{Emit, Fault, FaultCode, FaultOrigin, NoConfigMutation};
use semio_framework_tool_machine::{node_drag_emit, node_graph_edit_rows, NodeDragEmit, NodeDragRecord, NodeGraphAuthoringRow, NodeGraphEditRow};
use {semio_s_artifact_stdio_semio_graph::schema::mutations::create_edge::CreateEdge, semio_s_artifact_stdio_semio_graph::schema::mutations::delete_edge::DeleteEdge, semio_s_artifact_stdio_semio_graph::schema::mutations::delete_node::DeleteNode, semio_s_artifact_stdio_semio_graph::schema::mutations::drag_nodes::DragNodes, semio_s_artifact_stdio_semio_graph::schema::mutations::SemioGraphMutation};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphSnapshot};

/// 🪪️ The editor app id every drag transaction's `tool` is scoped by: `<appId>#nodeGraphEdit`.
pub const TRINITY_REWRITING_EDITOR_APP_ID: &str = "s.trinity.rewriting@1/*#editor";

/// 🖼️ The canvas a row was drawn on: the editable working graph, an editable rule side, or a read-only view.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Canvas {
    Working,
    Rule(RuleSide),
    ReadOnly,
}

impl Canvas {
    fn of(surface_id: &str) -> Self {
        match crate::editor::rewriting::ui::canvas_surface(surface_id) {
            crate::editor::rewriting::ids::TRINITY_REWRITING_PLAY_SURFACE_BEFORE => Self::Working,
            crate::editor::rewriting::ids::TRINITY_REWRITING_PLAY_SURFACE_LHS => Self::Rule(RuleSide::Left),
            crate::editor::rewriting::ids::TRINITY_REWRITING_PLAY_SURFACE_RHS => Self::Rule(RuleSide::Right),
            _ => Self::ReadOnly,
        }
    }
}

/// 🚫️ The named refusal of one row this command cannot map.
fn refuse(reason: impl std::fmt::Display) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new("trinity.rewriting.node-graph.row"), format!("nodeGraphEdit refusal: {reason}"))
}

/// 🔌️ The node and port a row endpoint names on the working graph: a bare node for a node-level endpoint, else `node@port`.
fn endpoint(node_id: &str, port_id: &str) -> (GraphNodeId, Option<String>) {
    (GraphNodeId::new(node_id), (!port_id.is_empty()).then(|| port_id.to_string()))
}

/// 🔑️ The key an endpoint is written as in a wire's id: `node@port`, or the bare node.
fn endpoint_key((node, port): &(GraphNodeId, Option<String>)) -> String {
    port.as_ref().map_or_else(|| node.value.clone(), |port| semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::graph::port_key(&node.value, port))
}

/// 🏷️ The edge kind a wire drawn on the working graph carries: the first edge kind the rule's working-graph manifest declares, else
/// the kind its existing wires carry; `None` when the graph names neither.
fn working_edge_kind(state: &RewritingSnapshot, work: &SemioGraphSnapshot) -> Option<String> {
    state.working_graph.manifest().ok().and_then(|manifest| manifest.edge_kinds.first().map(|kind| kind.name.clone())).or_else(|| work.edges.first().map(|edge| edge.kind.clone()))
}

/// 🧮️ What ONE working-canvas row means over the working child `work` the previous rows left: the drag records it releases and
/// the child leaves it makes.
fn working_row(state: &RewritingSnapshot, work: &SemioGraphSnapshot, row: NodeGraphEditRow) -> Result<(Vec<NodeDragRecord>, Vec<SemioGraphMutation>), Fault> {
    Ok(match row {
        NodeGraphEditRow::Move(record) => (vec![record], Vec::new()),
        NodeGraphEditRow::SetSlider { widget_id, .. } => return Err(refuse(format!("the graph has no inline slider {widget_id:?}"))),
        NodeGraphEditRow::InsertPort { node_id, .. } => return Err(refuse(format!("node {node_id:?} has no variadic port"))),
        NodeGraphEditRow::Author(NodeGraphAuthoringRow::Insert { kind, x, y, .. }) => (Vec::new(), vec![super::add_working_node_command::created_node(state, work, Some(&kind), None, x, y)?]),
        NodeGraphEditRow::Author(row) => return Err(refuse(format!("the graph has no operation {:?}", row.operation()))),
        NodeGraphEditRow::Connect { source_node_id, source_port_id, target_node_id, target_port_id } => {
            let kind = working_edge_kind(state, work).ok_or_else(|| refuse("the working graph names no edge kind a wire could carry"))?;
            let (source, target) = (endpoint(&source_node_id, &source_port_id), endpoint(&target_node_id, &target_port_id));
            let id = GraphEdgeId::new(format!("{}->{}", endpoint_key(&source), endpoint_key(&target)));
            let drawn = (source != target).then(|| SemioGraphMutation::CreateEdge(CreateEdge { id, source: source.0, target: target.0, kind, label: String::new(), source_port: source.1, target_port: target.1, properties: Vec::new(), at: None }));
            (Vec::new(), drawn.into_iter().collect())
        }
        NodeGraphEditRow::Disconnect { synapse_id } => (Vec::new(), vec![SemioGraphMutation::DeleteEdge(DeleteEdge { id: GraphEdgeId::new(synapse_id) })]),
        NodeGraphEditRow::Delete { node_ids, synapse_ids } => {
            let incident = |edge_source: &str, edge_target: &str| node_ids.iter().any(|id| id == edge_source || id == edge_target);
            let mut leaves = Vec::new();
            for node in &node_ids {
                leaves.extend(work.edges.iter().filter(|edge| edge.source.value == *node || edge.target.value == *node).map(|edge| SemioGraphMutation::DeleteEdge(DeleteEdge { id: edge.id.clone() })));
                leaves.push(SemioGraphMutation::DeleteNode(DeleteNode { id: GraphNodeId::new(node.clone()) }));
            }
            let named_apart = synapse_ids.into_iter().filter(|id| !work.edges.iter().any(|edge| edge.id.value == *id && incident(&edge.source.value, &edge.target.value)));
            leaves.extend(named_apart.map(|id| SemioGraphMutation::DeleteEdge(DeleteEdge { id: GraphEdgeId::new(id) })));
            (Vec::new(), leaves)
        }
    })
}

/// 🧮️ What ONE rule-canvas row means over the rule `state` the previous rows left: the drag records it releases and the parent
/// leaves it makes. Gestures that the canvas cannot carry are refused by name.
fn rule_row(state: &RewritingSnapshot, side: RuleSide, row: NodeGraphEditRow) -> Result<(Vec<NodeDragRecord>, Vec<RewriteRuleMutation>), Fault> {
    let rule = &state.rule;
    let port = |id: &str| id.rsplit_once('@').map_or_else(|| id.to_owned(), |(_, port)| port.to_owned());
    let made = match row {
        NodeGraphEditRow::Move(record) => return Ok((vec![record], Vec::new())),
        NodeGraphEditRow::SetSlider { widget_id, .. } => return Err(refuse(format!("the graph has no inline slider {widget_id:?}"))),
        NodeGraphEditRow::InsertPort { node_id, .. } => return Err(refuse(format!("node {node_id:?} has no variadic port"))),
        NodeGraphEditRow::Connect { source_node_id, source_port_id, target_node_id, target_port_id } => rule_gestures::connect(rule, side, (&source_node_id, &port(&source_port_id)), (&target_node_id, &port(&target_port_id))).map_err(refused)?,
        NodeGraphEditRow::Disconnect { synapse_id } => rule_gestures::delete(rule, side, &[], &[synapse_id]).map_err(refused)?,
        NodeGraphEditRow::Delete { node_ids, synapse_ids } => rule_gestures::delete(rule, side, &node_ids, &synapse_ids).map_err(refused)?,
        NodeGraphEditRow::Author(NodeGraphAuthoringRow::Insert { kind, x, y, .. }) => rule_gestures::insert_node(rule, side, Some(&kind), x, y),
        NodeGraphEditRow::Author(NodeGraphAuthoringRow::InsertWired { x, y, node_id, port_id, from_output, .. }) => rule_gestures::insert_connected(rule, side, (&node_id, &port(&port_id)), from_output, None, x, y).map_err(refused)?,
        NodeGraphEditRow::Author(row) => return Err(refuse(format!("a rule canvas has no operation {:?}", row.operation()))),
    };
    Ok((Vec::new(), made))
}

/// 🕹️ The emit of one working-canvas batch: every row is read on the working child the previous ones left and a leaf the child
/// refuses is dropped; a released drag commits all leaves as ONE child tool transaction.
fn working_graph_edit(state: &RewritingSnapshot, children: &ChildContentView, rows: Vec<NodeGraphEditRow>, authoring_seed: &str) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    let mut work = SemioGraphSnapshot::clone(&*read(state, children)?);
    let (mut records, mut leaves) = (Vec::new(), Vec::new());
    for row in rows {
        let (released, made) = working_row(state, &work, row)?;
        let drags = released.iter().filter(|record| record.moves()).map(|record| SemioGraphMutation::DragNodes(DragNodes { targets: record.node_ids.iter().map(|id| GraphNodeId::new(id.clone())).collect(), dx: record.dx, dy: record.dy }));
        for leaf in drags.chain(made).collect::<Vec<_>>() {
            if admit(&mut work, &leaf) {
                leaves.push(leaf);
            }
        }
        records.extend(released);
    }
    let Some(gesture) = records.first().map(|record| record.gesture_id.clone()) else {
        return Ok(working_child_emit(state, leaves));
    };
    Ok(match node_drag_emit(TRINITY_REWRITING_EDITOR_APP_ID, "nodeGraphEdit", authoring_seed, &gesture, leaves) {
        NodeDragEmit::Commit(transaction, leaves) => Emit { transaction: Some(transaction), ..working_child_emit(state, leaves) },
        NodeDragEmit::Plain(leaves) => working_child_emit(state, leaves),
        NodeDragEmit::Nothing => Emit::default(),
    })
}

/// 🕹️ The emit of one `nodeGraphEdit` batch on the canvas `surface_id`: the rows (`operations_json`, the JSON array the host sent)
/// decode as one closed batch — any malformed row refuses all of them. The working canvas edits the composed `workingGraph` child
/// (read through `children`); a rule canvas reads every row on the rule the previous ones left and drops a leaf the running rule
/// refuses. A batch that released a drag is ONE tool transaction of all its leaves, the ref minted from the admission's
/// `authoring_seed`, the host clock and `<appId>#nodeGraphEdit`, the press named by the first record; a view without command
/// authority (no seed) publishes the leaves plainly; a batch without a drag is a plain edit.
pub fn node_graph_edit(state: &RewritingSnapshot, children: &ChildContentView, surface_id: &str, operations_json: &str, authoring_seed: &str) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    let operations = semio_framework_pack_json::parse(operations_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| refuse(format!("the operations are not JSON: {error}")))?;
    let rows = node_graph_edit_rows(&semio_framework_value::DslValue::object([("operations".into(), semio_framework_pack_json::to_dsl_value(&operations))])).map_err(refuse)?;
    let side = match Canvas::of(surface_id) {
        Canvas::Working => return working_graph_edit(state, children, rows, authoring_seed),
        Canvas::Rule(side) => side,
        Canvas::ReadOnly => return Err(refuse("the canvas is read-only")),
    };
    let mut running = state.clone();
    let (mut records, mut leaves) = (Vec::new(), Vec::new());
    for row in rows {
        let (released, made) = rule_row(&running, side, row)?;
        let drags = released.iter().filter(|record| record.moves()).flat_map(|record| rule_gestures::move_nodes(&running, &record.node_ids, record.dx, record.dy)).collect::<Vec<_>>();
        for leaf in drags.into_iter().chain(made) {
            if apply_rewrite_rule_mutation(&mut running, &leaf).is_ok() {
                leaves.push(leaf);
            }
        }
        records.extend(released);
    }
    let Some(gesture) = records.first().map(|record| record.gesture_id.clone()) else {
        return Ok(Emit::mutations(leaves));
    };
    Ok(node_drag_emit(TRINITY_REWRITING_EDITOR_APP_ID, "nodeGraphEdit", authoring_seed, &gesture, leaves).into())
}
