//! 🎲️ Releases from the shared Puzzle board host, projected onto the authored rule or working graph.

use crate::editor::rewriting::{ids::*, rule_gestures};
use crate::editor::rewriting::commands::rule_edits::refused;
use crate::editor::rewriting::rule_views::RuleSide;
use crate::standards::v1::subsets::any::content::{admit, read, working_child_emit};
use crate::standards::v1::subsets::any::schema::mutations::RewriteRuleMutation;
use crate::standards::v1::subsets::any::schema::operations::apply_rewrite_rule_mutation;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use crate::viewer::rewriting::rule_canvas::board_handle_parts;
use semio_framework_pack_json::{JsonMemberPolicy, Value};
use semio_framework_tool_machine::{node_drag_emit, NodeDragEmit, NodeDragRecord};
use semio_plugin::app::ChildContentView;
use semio_plugin::{Emit, Fault, FaultCode, FaultOrigin, InteractionWrite, NoConfigMutation};
use semio_s_artifact_stdio_semio_graph::schema::mutations::{create_edge::CreateEdge, delete_edge::DeleteEdge, delete_node::DeleteNode, drag_nodes::DragNodes, SemioGraphMutation};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphSnapshot};

const EDITOR_APP: &str = "s.trinity.rewriting@1/*#editor";
const BOARD_ACTION: &str = "applyBoardEvents";

#[derive(Clone, Copy)]
enum Canvas {
    Working,
    Rule(RuleSide),
    Preview,
}

impl Canvas {
    fn of(surface_id: &str) -> Result<Self, Fault> {
        Ok(match crate::editor::rewriting::ui::canvas_surface(surface_id) {
            TRINITY_REWRITING_PLAY_SURFACE_BEFORE => Self::Working,
            TRINITY_REWRITING_PLAY_SURFACE_LHS => Self::Rule(RuleSide::Left),
            TRINITY_REWRITING_PLAY_SURFACE_RHS => Self::Rule(RuleSide::Right),
            TRINITY_REWRITING_PLAY_SURFACE_AFTER => Self::Preview,
            _ => return Err(refuse("unknown surface")),
        })
    }

    fn domain(&self) -> &'static str {
        match self {
            Self::Rule(_) => RULE_DOMAIN,
            Self::Working | Self::Preview => GRAPH_DOMAIN,
        }
    }
}

enum Edit<'a> {
    Move(NodeDragRecord),
    Connect { source: (&'a str, &'a str), target: (&'a str, &'a str) },
    Delete(&'a str),
    Disconnect(&'a str),
}

fn refuse(reason: impl std::fmt::Display) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new("trinity.rewriting.board-events"), format!("Board event refused: {reason}"))
}

fn name<'a>(value: &'a Value, key: &str) -> Result<&'a str, Fault> {
    value.get(key).and_then(Value::as_str).filter(|id| !id.is_empty()).ok_or_else(|| refuse(format!("missing {key}")))
}

fn ids(value: &Value, key: &str) -> Result<Vec<String>, Fault> {
    value.get(key).and_then(Value::as_array).ok_or_else(|| refuse(format!("missing {key}")))?
        .iter().map(|value| value.as_str().filter(|id| !id.is_empty()).map(str::to_owned).ok_or_else(|| refuse(format!("invalid id in {key}")))).collect()
}

fn movement(payload: &Value) -> Result<NodeDragRecord, Fault> {
    let coordinate = |key| payload.get(key).and_then(Value::as_f64).filter(|value| value.is_finite()).ok_or_else(|| refuse(format!("invalid {key}")));
    let node_ids = ids(payload, "targets")?;
    if node_ids.iter().collect::<std::collections::BTreeSet<_>>().len() != node_ids.len() {
        return Err(refuse("duplicate gesture target"));
    }
    Ok(NodeDragRecord {
        gesture_id: name(payload, "gestureId")?.to_owned(),
        node_ids,
        dx: coordinate("dx")?,
        dy: coordinate("dy")?,
    })
}

fn connection(payload: &Value) -> Result<Edit<'_>, Fault> {
    let endpoint = |key| board_handle_parts(name(payload, key)?).ok_or_else(|| refuse(format!("invalid {key} handle")));
    Ok(Edit::Connect { source: endpoint("source")?, target: endpoint("target")? })
}

fn decode(rows: &[Value]) -> Result<(Vec<Edit<'_>>, Option<Vec<String>>), Fault> {
    let mut edits = Vec::new();
    let mut selection = None;
    for row in rows {
        let payload = row.get("payload").ok_or_else(|| refuse("missing payload"))?;
        match name(row, "name")? {
            "select" => selection = Some(ids(payload, "ids")?),
            "gesture" if name(payload, "kind")? == "drag" => {
                edits.push(Edit::Move(movement(payload)?));
                for link in payload.get("proximity").and_then(Value::as_array).into_iter().flatten() {
                    edits.push(connection(link)?);
                }
            }
            "edgeCreate" => edits.push(connection(payload)?),
            "edgeDelete" => edits.push(Edit::Disconnect(name(payload, "id")?)),
            "nodeDelete" => edits.push(Edit::Delete(name(payload, "id")?)),
            "gesture" | "preselectCancel" | "brushCandidates" | "proximityConnect" | "indirectConnect" => {}
            other => return Err(refuse(format!("unsupported event {other}"))),
        }
    }
    Ok((edits, selection))
}

fn edge_mutation(id: GraphEdgeId) -> SemioGraphMutation {
    SemioGraphMutation::DeleteEdge(DeleteEdge { id })
}

fn working_row(state: &RewritingSnapshot, graph: &SemioGraphSnapshot, row: Edit<'_>) -> Result<Vec<SemioGraphMutation>, Fault> {
    Ok(match row {
        Edit::Move(record) => record.moves().then(|| SemioGraphMutation::DragNodes(DragNodes { targets: record.node_ids.into_iter().map(GraphNodeId::new).collect(), dx: record.dx, dy: record.dy })).into_iter().collect(),
        Edit::Connect { source, target } => {
            if source == target { return Ok(Vec::new()); }
            let kind = state.working_graph.manifest().ok().and_then(|manifest| manifest.edge_kinds.first().map(|kind| kind.name.clone()))
                .or_else(|| graph.edges.first().map(|edge| edge.kind.clone())).ok_or_else(|| refuse("the working graph has no edge kind"))?;
            let key = |(node, port): (&str, &str)| if port.is_empty() { node.to_owned() } else { semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::graph::port_key(node, port) };
            let base = format!("{}->{}", key(source), key(target));
            let mut id = GraphEdgeId::new(base.clone());
            for index in 2.. {
                if !graph.edges.iter().any(|edge| edge.id == id) { break; }
                id = GraphEdgeId::new(format!("{base}#{index}"));
            }
            vec![SemioGraphMutation::CreateEdge(CreateEdge {
                id, kind, label: String::new(), source: GraphNodeId::new(source.0), target: GraphNodeId::new(target.0),
                source_port: (!source.1.is_empty()).then(|| source.1.to_owned()),
                target_port: (!target.1.is_empty()).then(|| target.1.to_owned()),
                properties: Vec::new(), at: None,
            })]
        }
        Edit::Disconnect(id) => vec![edge_mutation(GraphEdgeId::new(id))],
        Edit::Delete(id) => {
            if !graph.nodes.iter().any(|node| node.id.value == id) {
                return Ok(graph.edges.iter().filter(|edge| edge.id.value == id).map(|edge| edge_mutation(edge.id.clone())).collect());
            }
            graph.edges.iter().filter(|edge| edge.source.value == id || edge.target.value == id).map(|edge| edge_mutation(edge.id.clone()))
                .chain(std::iter::once(SemioGraphMutation::DeleteNode(DeleteNode { id: GraphNodeId::new(id) }))).collect()
        }
    })
}

fn rule_row(state: &RewritingSnapshot, side: RuleSide, row: Edit<'_>) -> Result<Vec<RewriteRuleMutation>, Fault> {
    let rule = &state.rule;
    Ok(match row {
        Edit::Move(record) => rule_gestures::move_nodes(state, &record.node_ids, record.dx, record.dy),
        Edit::Connect { source, target } => rule_gestures::connect(rule, side, source, target).map_err(refused)?,
        Edit::Disconnect(id) => rule_gestures::delete(rule, side, &[], &[id.to_owned()]).map_err(refused)?,
        Edit::Delete(id) if rule.node(id).is_some() => rule_gestures::delete(rule, side, &[id.to_owned()], &[]).map_err(refused)?,
        Edit::Delete(id) if rule.edge(id).is_some() => rule_gestures::delete(rule, side, &[], &[id.to_owned()]).map_err(refused)?,
        Edit::Delete(_) => Vec::new(),
    })
}

fn working_edit(state: &RewritingSnapshot, graph: &mut SemioGraphSnapshot, rows: Vec<Edit<'_>>, seed: &str, gesture: Option<&str>) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    let mut leaves = Vec::new();
    for row in rows {
        for leaf in working_row(state, graph, row)? {
            if admit(graph, &leaf) { leaves.push(leaf); }
        }
    }
    let Some(gesture) = gesture else { return Ok(working_child_emit(state, leaves)) };
    Ok(match node_drag_emit(EDITOR_APP, BOARD_ACTION, seed, gesture, leaves) {
        NodeDragEmit::Commit(transaction, leaves) => Emit { transaction: Some(transaction), ..working_child_emit(state, leaves) },
        NodeDragEmit::Plain(leaves) => working_child_emit(state, leaves),
        NodeDragEmit::Nothing => Emit::default(),
    })
}

fn rule_edit(state: &mut RewritingSnapshot, side: RuleSide, rows: Vec<Edit<'_>>, seed: &str, gesture: Option<&str>) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    let mut leaves = Vec::new();
    for row in rows {
        for leaf in rule_row(state, side, row)? {
            if apply_rewrite_rule_mutation(state, &leaf).is_ok() { leaves.push(leaf); }
        }
    }
    Ok(match gesture {
        Some(gesture) => node_drag_emit(EDITOR_APP, BOARD_ACTION, seed, gesture, leaves).into(),
        None => Emit::mutations(leaves),
    })
}

fn selection_write(canvas: &Canvas, selection: Vec<String>, rule: &RewritingSnapshot, graph: Option<&SemioGraphSnapshot>) -> InteractionWrite {
    let targets = selection.into_iter().filter_map(|id| {
        let (is_node, is_edge) = match canvas {
            Canvas::Rule(_) => (rule.rule.node(&id).is_some(), rule.rule.edge(&id).is_some()),
            _ => (
                graph.is_some_and(|graph| graph.nodes.iter().any(|node| node.id.value == id)),
                graph.is_some_and(|graph| graph.edges.iter().any(|edge| edge.id.value == id)),
            ),
        };
        let (granularity, element) = if is_node { ("node", id) } else if is_edge { ("edge", id) } else if let Some((node, _)) = board_handle_parts(&id) { ("node", node.to_owned()) } else { return None };
        Some(protocol::InteractionTarget { granularity: granularity.into(), id: element })
    }).collect();
    InteractionWrite { domain: canvas.domain().into(), targets, merge: protocol::MergeMode::Replace }
}

/// 🎰️ Applies one terminal board flush, retaining the final selection and one history row per drag.
pub fn apply_board_events(state: &RewritingSnapshot, children: &ChildContentView, surface_id: &str, events_json: &str, authoring_seed: &str) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    let canvas = Canvas::of(surface_id)?;
    let value = semio_framework_pack_json::parse(events_json, JsonMemberPolicy::Reject).map_err(refuse)?;
    let (edits, selection) = decode(value.as_array().ok_or_else(|| refuse("expected an event array"))?)?;
    let gesture = edits.iter().find_map(|edit| match edit { Edit::Move(record) => Some(record.gesture_id.clone()), _ => None });
    if edits.is_empty() && selection.is_none() {
        return Ok(Emit::default());
    }
    let mut emit;
    let write = match canvas {
        Canvas::Rule(side) => {
            if edits.is_empty() {
                emit = Emit::default();
                selection.map(|ids| selection_write(&canvas, ids, state, None))
            } else {
                let mut running = state.clone();
                emit = rule_edit(&mut running, side, edits, authoring_seed, gesture.as_deref())?;
                selection.map(|ids| selection_write(&canvas, ids, &running, None))
            }
        }
        Canvas::Working if !edits.is_empty() => {
            let mut graph = SemioGraphSnapshot::clone(&*read(state, children)?);
            emit = working_edit(state, &mut graph, edits, authoring_seed, gesture.as_deref())?;
            selection.map(|ids| selection_write(&canvas, ids, state, Some(&graph)))
        }
        Canvas::Working | Canvas::Preview => {
            emit = Emit::default();
            let graph = read(state, children)?;
            selection.map(|ids| selection_write(&canvas, ids, state, Some(&graph)))
        }
    };
    emit.interaction_writes.extend(write);
    Ok(emit)
}

/// ➕️ Places a catalogue node on its addressed editable board.
pub fn add_board_node(state: &RewritingSnapshot, children: &ChildContentView, surface_id: &str, kind: &str, x: f64, y: f64) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    if kind.is_empty() || !x.is_finite() || !y.is_finite() { return Err(refuse("invalid catalogue placement")); }
    match Canvas::of(surface_id)? {
        Canvas::Working => super::add_working_node_command::add_working_node_command(state, children, Some(kind), None, x, y),
        Canvas::Rule(side) => Ok(Emit::mutations(rule_gestures::insert_node(&state.rule, side, Some(kind), x, y))),
        Canvas::Preview => Err(refuse("preview is read-only")),
    }
}

#[cfg(test)]
mod catalogue_tests {
    use super::*;
    #[test]
    fn rule_drop_uses_world_position_and_preview_refuses() {
        let mut state = RewritingSnapshot::default();
        let result = add_board_node(&state, &ChildContentView::EMPTY, TRINITY_REWRITING_PLAY_SURFACE_LHS, "junction", 17.0, -23.0).unwrap();
        for mutation in &result.artifact_mutations { apply_rewrite_rule_mutation(&mut state, mutation).unwrap(); }
        assert_eq!(state.rule.nodes.len(), 1);
        let point = state.rule_layout.get(&state.rule.nodes[0].var).unwrap();
        assert_eq!((point.x, point.y), (17.0, -23.0));
        assert!(add_board_node(&state, &ChildContentView::EMPTY, TRINITY_REWRITING_PLAY_SURFACE_AFTER, "junction", 1.0, 2.0).is_err());
        assert!(add_board_node(&state, &ChildContentView::EMPTY, "unknown", "junction", 1.0, 2.0).is_err());
    }
}
