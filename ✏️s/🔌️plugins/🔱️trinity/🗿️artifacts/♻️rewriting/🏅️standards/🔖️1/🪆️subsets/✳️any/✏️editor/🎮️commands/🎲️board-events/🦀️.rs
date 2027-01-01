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

#[path = "physical_identity.rs"]
mod physical_identity;

#[path = "delete-selection-ordinals.rs"]
mod delete_selection_ordinals;

const WORKING_DELETE_MAX_TARGETS: usize = 8_192;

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
    let source = name(payload, "source")?;
    let target = name(payload, "target")?;
    if source == target {
        return Err(refuse("a connection needs two physical handles"));
    }
    let source = board_handle_parts(source).ok_or_else(|| refuse("invalid source handle"))?;
    let target = board_handle_parts(target).ok_or_else(|| refuse("invalid target handle"))?;
    Ok(Edit::Connect { source, target })
}

fn decode<'a>(rows: &'a [Value], retained: &[String]) -> Result<(Vec<Edit<'a>>, Option<Vec<String>>), Fault> {
    let mut edits = Vec::new();
    let mut selection = None;
    for row in rows {
        let payload = row.get("payload").ok_or_else(|| refuse("missing payload"))?;
        match name(row, "name")? {
            "select" => {
                let next = ids(payload, "ids")?;
                let merge = payload.get("gestureMergeMode").and_then(Value::as_str);
                let anchor = matches!(merge, Some("additive" | "subtractive" | "invertive")).then(|| ids(payload, "anchorIds").ok()).flatten();
                selection = Some(if let Some(anchor) = anchor {
                    let anchor: std::collections::HashSet<_> = anchor.into_iter().collect();
                    let mut seen = std::collections::HashSet::new();
                    selection.take().unwrap_or_else(|| retained.to_vec()).into_iter().filter(|id| !anchor.contains(id)).chain(next).filter(|id| seen.insert(id.clone())).collect()
                } else { next });
            },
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

fn first_working_edge_id<'a>(base: &str, ids: impl Iterator<Item = &'a str>) -> String {
    let mut has_base = false;
    let mut occupied = std::collections::HashSet::new();
    for suffix in ids.filter_map(|id| id.strip_prefix(base)) {
        if suffix.is_empty() {
            has_base = true;
        } else if let Some(number) = suffix.strip_prefix('#') {
            if matches!(number.as_bytes().first(), Some(b'1'..=b'9')) {
                if let Ok(index) = number.parse::<usize>() {
                    occupied.insert(index);
                }
            }
        }
    }
    if !has_base {
        return base.to_owned();
    }
    let index = (2..).find(|index| !occupied.contains(index)).expect("finite graph leaves a free edge id");
    format!("{base}#{index}")
}

/// 🧷️ Captures explicit selection ordinals against the exact published child revision.
pub fn working_selection_delete_command(
    state: &RewritingSnapshot, children: &ChildContentView, nodes: &[String], edges: &[String],
) -> Result<Option<crate::editor::rewriting::TrinityRewritingCommand>, Fault> {
    use crate::editor::rewriting::TrinityRewritingCommand;
    if nodes.is_empty() && edges.is_empty() { return Ok(None); }
    let graph = read(state, children)?;
    let wanted_nodes: std::collections::HashSet<&str> = nodes.iter().map(String::as_str).collect();
    let wanted_edges: std::collections::HashSet<&str> = edges.iter().map(String::as_str).collect();
    if wanted_nodes.len() + wanted_edges.len() > WORKING_DELETE_MAX_TARGETS {
        return Err(refuse("invalid working selection"));
    }
    let nodes = working_selection_ordinals(&wanted_nodes, graph.nodes.iter().map(|node| node.id.value.as_str()))?;
    let edges = working_selection_ordinals(&wanted_edges, graph.edges.iter().map(|edge| edge.id.value.as_str()))?;
    let revision = working_child_revision(state, children)?;
    Ok(Some(TrinityRewritingCommand::DeleteWorkingSelection { revision, nodes, edges }))
}

fn working_selection_ordinals<'a>(ids: &std::collections::HashSet<&str>, values: impl Iterator<Item = &'a str>) -> Result<Vec<String>, Fault> {
    if ids.is_empty() { return Ok(Vec::new()); }
    let found = values.enumerate().filter(|(_, id)| ids.contains(id)).map(|(index, _)| u32::try_from(index).map_err(refuse)).collect::<Result<Vec<_>, _>>()?;
    if found.len() != ids.len() { return Err(refuse("working selection no longer exists")); }
    delete_selection_ordinals::encode_selection_ordinals(&found).map_err(|error| refuse(format!("{error:?}")))
}

/// 🗃️ Applies a single revision-bound working selection edit, including incident edges, on the child lane.
pub fn delete_working_selection(
    state: &RewritingSnapshot, children: &ChildContentView, revision: &str, nodes: &[String], edges: &[String],
) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    if working_child_revision(state, children)? != revision {
        return Err(Fault::new(FaultOrigin::App, FaultCode::new("trinity.rewriting.child-changed"), "the graph changed before selection deletion"));
    }
    let ordinals = |chunks| delete_selection_ordinals::decode_selection_ordinals(chunks).map_err(|error| refuse(format!("{error:?}")));
    let nodes = ordinals(nodes)?;
    let edges = ordinals(edges)?;
    if nodes.len() + edges.len() > WORKING_DELETE_MAX_TARGETS { return Err(refuse("working selection exceeds one Board page")); }
    let graph = read(state, children)?;
    let node_ids = nodes.iter().map(|&index| graph.nodes.get(index as usize).map(|node| &node.id).ok_or_else(|| refuse("invalid node ordinal"))).collect::<Result<Vec<_>, _>>()?;
    if edges.last().is_some_and(|&index| index as usize >= graph.edges.len()) { return Err(refuse("invalid edge ordinal")); }
    if node_ids.is_empty() {
        let leaves = edges.into_iter().map(|index| edge_mutation(graph.edges[index as usize].id.clone())).collect();
        return Ok(working_child_emit(state, leaves));
    }
    let selected_nodes: std::collections::HashSet<&str> = node_ids.iter().map(|id| id.value.as_str()).collect();
    let mut selected_edges = edges.into_iter().map(|index| index as usize).peekable();
    let mut leaves = Vec::new();
    for (index, edge) in graph.edges.iter().enumerate() {
        let explicit = selected_edges.peek() == Some(&index);
        if explicit { selected_edges.next(); }
        if explicit || selected_nodes.contains(edge.source.value.as_str()) || selected_nodes.contains(edge.target.value.as_str()) {
            leaves.push(edge_mutation(edge.id.clone()));
        }
    }
    leaves.extend(node_ids.into_iter().map(|id| SemioGraphMutation::DeleteNode(DeleteNode { id: id.clone() })));
    Ok(working_child_emit(state, leaves))
}

fn working_child_revision(state: &RewritingSnapshot, children: &ChildContentView) -> Result<String, Fault> {
    let identity = children.revision(crate::standards::v1::subsets::any::content::WORKING_CHILD_SLOT, &state.working_graph.content.child_id)?;
    Ok(base64_codec::base64_url_encode(&identity))
}

fn working_row(state: &RewritingSnapshot, graph: &SemioGraphSnapshot, row: Edit<'_>) -> Result<Vec<SemioGraphMutation>, Fault> {
    Ok(match row {
        Edit::Move(record) => record.moves().then(|| SemioGraphMutation::DragNodes(DragNodes { targets: record.node_ids.into_iter().map(GraphNodeId::new).collect(), dx: record.dx, dy: record.dy })).into_iter().collect(),
        Edit::Connect { source, target } => {
            let kind = state.working_graph.manifest().ok().and_then(|manifest| manifest.edge_kinds.first().map(|kind| kind.name.clone()))
                .or_else(|| graph.edges.first().map(|edge| edge.kind.clone())).ok_or_else(|| refuse("the working graph has no edge kind"))?;
            let key = |(node, port): (&str, &str)| if port.is_empty() { node.to_owned() } else { semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::graph::port_key(node, port) };
            let base = format!("{}->{}", key(source), key(target));
            let id = GraphEdgeId::new(first_working_edge_id(&base, graph.edges.iter().map(|edge| edge.id.value.as_str())));
            vec![SemioGraphMutation::CreateEdge(CreateEdge {
                id, kind, label: String::new(), source: GraphNodeId::new(source.0), target: GraphNodeId::new(target.0),
                source_port: (!source.1.is_empty()).then(|| source.1.to_owned()),
                target_port: (!target.1.is_empty()).then(|| target.1.to_owned()),
                properties: Vec::new(), at: None,
            })]
        }
        Edit::Disconnect(id) if physical_handle(&Canvas::Working, id, state, Some(graph)) || graph.nodes.iter().any(|node| node.id.value == id) => Vec::new(),
        Edit::Disconnect(id) => vec![edge_mutation(GraphEdgeId::new(id))],
        Edit::Delete(id) if physical_handle(&Canvas::Working, id, state, Some(graph)) || (graph.nodes.iter().any(|node| node.id.value == id) && graph.edges.iter().any(|edge| edge.id.value == id)) => Vec::new(),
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
        Edit::Disconnect(id) if physical_handle(&Canvas::Rule(side), id, state, None) || rule.node(id).is_some() => Vec::new(),
        Edit::Disconnect(id) => rule_gestures::delete(rule, side, &[], &[id.to_owned()]).map_err(refused)?,
        Edit::Delete(id) if physical_handle(&Canvas::Rule(side), id, state, None) || (rule.node(id).is_some() && rule.edge(id).is_some()) => Vec::new(),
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

fn physical_handle(canvas: &Canvas, id: &str, rule: &RewritingSnapshot, graph: Option<&SemioGraphSnapshot>) -> bool {
    let Some((node, port)) = board_handle_parts(id) else { return false };
    match canvas {
        Canvas::Rule(side) => rule.rule.node(node).is_some_and(|item| side.draws(item.role) && (port.is_empty() || item.ports.iter().any(|entry| entry.id == port && crate::viewer::rewriting::rule_views::draws_port(item, entry, *side) && (!id.starts_with("s") || matches!(entry.direction, None | Some(crate::standards::v1::subsets::any::schema::rule::RulePortDirection::Undirected)))))),
        _ => graph.is_some_and(|graph| graph.nodes.iter().any(|item| item.id.value == node && (port.is_empty() || item.ports.iter().any(|entry| entry.name == port && (!id.starts_with("s") || matches!(entry.kind, semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphPortKind::InOut)))))),
    }
}

fn selection_write(canvas: &Canvas, selection: Vec<String>, rule: &RewritingSnapshot, graph: Option<&SemioGraphSnapshot>) -> InteractionWrite {
    let mut seen = std::collections::BTreeSet::new();
    let targets = selection.into_iter().filter_map(|id| {
        if !seen.insert(id.clone()) { return None; }
        let (is_node, is_edge) = match canvas {
            Canvas::Rule(side) => (rule.rule.node(&id).is_some_and(|node| side.draws(node.role)), rule.rule.edge(&id).is_some_and(|edge| side.draws(edge.role) && [&edge.source.node, &edge.target.node].into_iter().all(|node| rule.rule.node(node).is_some_and(|item| side.draws(item.role))))),
            _ => (
                graph.is_some_and(|graph| graph.nodes.iter().any(|node| node.id.value == id)),
                graph.is_some_and(|graph| graph.edges.iter().any(|edge| edge.id.value == id)),
            ),
        };
        let is_handle = physical_handle(canvas, &id, rule, graph);
        let granularity = match physical_identity::classify(is_node, is_edge, is_handle)? {
            physical_identity::PhysicalIdentity::Node => "node",
            physical_identity::PhysicalIdentity::Edge => "edge",
            physical_identity::PhysicalIdentity::Handle => "handle",
        };
        Some(protocol::InteractionTarget { granularity: granularity.into(), id })
    }).collect();
    InteractionWrite { domain: canvas.domain().into(), targets, merge: protocol::MergeMode::Replace }
}

/// 🪟️ Filters a retained window selection to physical identities visible on this rule side.
pub fn visible_rule_selection(state: &RewritingSnapshot, side: RuleSide, ids: &[String]) -> Vec<String> {
    selection_write(&Canvas::Rule(side), ids.to_vec(), state, None).targets.into_iter().map(|target| target.id).collect()
}

/// 🎰️ Applies one terminal board flush, retaining the final selection and one history row per drag.
pub fn apply_board_events(state: &RewritingSnapshot, children: &ChildContentView, surface_id: &str, events_json: &str, authoring_seed: &str) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    apply_board_events_with_selection(state, children, surface_id, events_json, authoring_seed, &[])
}

/// 🧮️ Applies a Board flush against the selection captured for its owning window.
pub fn apply_board_events_with_selection(state: &RewritingSnapshot, children: &ChildContentView, surface_id: &str, events_json: &str, authoring_seed: &str, retained: &[String]) -> Result<Emit<RewriteRuleMutation, NoConfigMutation>, Fault> {
    let canvas = Canvas::of(surface_id)?;
    let value = semio_framework_pack_json::parse(events_json, JsonMemberPolicy::Reject).map_err(refuse)?;
    let (edits, selection) = decode(value.as_array().ok_or_else(|| refuse("expected an event array"))?, retained)?;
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
    fn paged_selection_rebases_each_valid_gesture_and_replaces_without_metadata() {
        let rows = semio_framework_pack_json::parse(include_str!("page-selection.json"), JsonMemberPolicy::Reject).unwrap();
        for row in rows.as_array().unwrap() {
            let strings = |key: &str| row.get(key).unwrap().as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect::<Vec<_>>();
            let (_, actual) = decode(row.get("events").unwrap().as_array().unwrap(), &strings("prior")).unwrap();
            assert_eq!(actual.unwrap(), strings("expected"));
        }
    }

    #[test]
    fn rule_board_flush_writes_the_full_rebased_physical_selection() {
        use crate::standards::v1::subsets::any::schema::rule::RuleNode;
        let mut state = RewritingSnapshot::default();
        state.rule.nodes = ["off", "a", "b"].into_iter().map(|id| RuleNode { var: id.into(), ..Default::default() }).collect();
        let rows = semio_framework_pack_json::parse(include_str!("page-selection.json"), JsonMemberPolicy::Reject).unwrap();
        for row in rows.as_array().unwrap() {
            let strings = |key: &str| row.get(key).unwrap().as_array().unwrap().iter().map(|value| value.as_str().unwrap().to_owned()).collect::<Vec<_>>();
            let events = row.get("events").unwrap().to_string();
            let emit = apply_board_events_with_selection(&state, &ChildContentView::EMPTY, TRINITY_REWRITING_PLAY_SURFACE_LHS, &events, "seed", &strings("prior")).unwrap();
            assert_eq!(emit.interaction_writes.len(), 1);
            let ids = emit.interaction_writes[0].targets.iter().map(|target| target.id.clone()).collect::<Vec<_>>();
            assert_eq!(ids, strings("expected"));
            assert!(emit.interaction_writes[0].targets.iter().all(|target| target.granularity == "node"));
        }
    }

    #[test]
    fn parallel_working_edge_ids_preserve_exact_existing_identities() {
        let cases = semio_framework_pack_json::parse(include_str!("../../🧪️tests/🧫️fixtures/🔗️edge-id.json"), JsonMemberPolicy::Reject).unwrap();
        for case in cases.as_array().unwrap() {
            let base = case.get("base").unwrap().as_str().unwrap();
            let occupied = case.get("occupied").unwrap().as_array().unwrap();
            let expected = case.get("expected").unwrap().as_str().unwrap();
            assert_eq!(first_working_edge_id(base, occupied.iter().map(|value| value.as_str().unwrap())), expected);
        }
    }
    #[test]
    fn dense_parallel_edge_ids_visit_each_identity_once() {
        let occupied = std::iter::once("a->a".to_owned())
            .chain((2..=4000).rev().map(|index| format!("a->a#{index}")))
            .collect::<Vec<_>>();
        let mut visited = 0;
        let id = first_working_edge_id("a->a", occupied.iter().map(String::as_str).inspect(|_| visited += 1));
        assert_eq!(id, "a->a#4001");
        assert_eq!(visited, occupied.len());
    }

    #[test]
    fn physical_selection_does_not_promote_a_port_to_its_owner() {
        use crate::standards::v1::subsets::any::schema::rule::{RuleNode, RulePort, RulePortDirection};
        let mut state = RewritingSnapshot::default();
        state.rule.nodes.push(RuleNode {
            var: "a".into(),
            ports: vec![RulePort { id: "socket".into(), direction: Some(RulePortDirection::Out), ..RulePort::default() }],
            ..RuleNode::default()
        });
        let fixture = semio_framework_pack_json::parse(include_str!("../../🧪️tests/🧫️fixtures/physical-selection.json"), JsonMemberPolicy::Reject).unwrap();
        for case in fixture.get("cases").unwrap().as_array().unwrap() {
            let ids = case.get("selected").unwrap().as_array().unwrap().iter().map(|id| id.as_str().unwrap().to_owned()).collect();
            let actual = selection_write(&Canvas::Rule(RuleSide::Left), ids, &state, None);
            let expected = case.get("targets").unwrap().as_array().unwrap();
            assert_eq!(actual.targets.len(), expected.len(), "{}", case.get("id").unwrap().as_str().unwrap());
            for (target, wanted) in actual.targets.iter().zip(expected) {
                assert_eq!(target.granularity, wanted.get("granularity").unwrap().as_str().unwrap());
                assert_eq!(target.id, wanted.get("id").unwrap().as_str().unwrap());
            }
        }
    }

    #[test]
    fn ambiguous_physical_identity_cannot_delete_its_owner() {
        use crate::standards::v1::subsets::any::schema::rule::{RuleNode, RulePort, RulePortDirection};
        let mut state = RewritingSnapshot::default();
        state.rule.nodes.push(RuleNode {
            var: "a".into(),
            ports: vec![RulePort { id: "socket".into(), direction: Some(RulePortDirection::Out), ..RulePort::default() }],
            ..RuleNode::default()
        });
        state.rule.nodes.push(RuleNode { var: "r1:asocket".into(), ..RuleNode::default() });
        let selection = selection_write(&Canvas::Rule(RuleSide::Left), vec!["r1:asocket".into()], &state, None);
        assert!(selection.targets.is_empty());
        assert!(rule_row(&state, RuleSide::Left, Edit::Delete("r1:asocket")).unwrap().is_empty());
    }

    #[test]
    fn ambiguous_graph_ids_are_not_selected_or_deleted() {
        use semio_s_artifact_stdio_semio_graph::schema::snapshot::{SemioGraphEdge, SemioGraphNode, SemioGraphPort, SemioGraphPortKind};
        let state = RewritingSnapshot::default();
        let mut graph = SemioGraphSnapshot::default();
        graph.nodes.push(SemioGraphNode { id: GraphNodeId::new("a"), ports: vec![SemioGraphPort { name: "socket".into(), kind: SemioGraphPortKind::Out, category: String::new(), properties: Vec::new() }], ..Default::default() });
        graph.nodes.push(SemioGraphNode { id: GraphNodeId::new("r1:asocket"), ..Default::default() });
        graph.edges.push(SemioGraphEdge { id: GraphEdgeId::new("r1:asocket"), ..Default::default() });
        assert!(selection_write(&Canvas::Working, vec!["r1:asocket".into()], &state, Some(&graph)).targets.is_empty());
        assert!(working_row(&state, &graph, Edit::Delete("r1:asocket")).unwrap().is_empty());
        assert!(working_row(&state, &graph, Edit::Disconnect("r1:asocket")).unwrap().is_empty());
    }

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
