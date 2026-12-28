//! 🧱️ The four graph windows: the two rule canvases with their role controls and the Before and After canvases over the
//! preview. Render reads the retained preview result and does no engine work.

use std::collections::{BTreeMap, BTreeSet};

use crate::editor::rewriting::ids::*;
use crate::editor::rewriting::messages::Message;
use crate::editor::rewriting::outcome;
use crate::editor::rewriting::preview::{PreviewStore, PreviewResult};
use crate::editor::rewriting::rule_views::{rule_view, RuleSide};
use crate::editor::rewriting::ui::{button, choice, graph_surface, line, stack, Canvas};
use crate::editor::rewriting::window_config::RewritingWindowConfig;
use crate::standards::v1::subsets::any::schema::rule::RuleRole;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use semio_ui_scene::{NodeGraphMark, NodeGraphMarkTone};
use semio_plugin::{BuiltNode, Locale, NodeGraphEdgeRecord, NodeGraphNodeRecord, NodeGraphPortRecord, UiAssemblyResult};
use semio_s_artifact_stdio_semio_graph::schema::snapshot::{SemioGraphPortKind, SemioGraphSnapshot};
use semio_s_trinity_port_graph_rewriting::{Effect, Explanation, Port, PortDirection, Step, Target, Value};

/// 🧾️ What a rule canvas is drawn from.
pub struct RuleCanvas<'a> {
    pub state: &'a RewritingSnapshot,
    pub config: &'a RewritingWindowConfig,
    pub selection: &'a [String],
    pub explanation: Option<&'a Explanation>,
    pub locale: Locale,
}

/// 🧾️ What the Before and After canvases are drawn from.
pub struct PreviewCanvas<'a> {
    pub graph: &'a SemioGraphSnapshot,
    pub state: &'a RewritingSnapshot,
    pub preview: &'a PreviewStore,
    pub config: &'a RewritingWindowConfig,
    pub selection: &'a [String],
    pub locale: Locale,
}

const INSERT_CAPABILITIES: &str = r#"{"wiring":"free","editRows":{"insert":true,"insertWired":{"neuronKind":"node","inputPortId":"in","outputPortId":"out"},"delete":true}}"#;
const WORKING_CAPABILITIES: &str = r#"{"wiring":"free","editRows":{"insert":true,"delete":true}}"#;
const VIEW_CAPABILITIES: &str = r#"{"wiring":"free"}"#;

/// 🖼️ One rule canvas under its role and building controls.
pub fn rule_canvas(side: RuleSide, context: &RuleCanvas<'_>) -> UiAssemblyResult<BuiltNode> {
    let locale = context.locale;
    let (surface_id, body, name) = match side {
        RuleSide::Left => (TRINITY_REWRITING_PLAY_SURFACE_LHS, "trinity-rewriting.lhs", semio_plugin::surface_name(locale, "Rule left side", "Regel linke Seite")),
        RuleSide::Right => (TRINITY_REWRITING_PLAY_SURFACE_RHS, "trinity-rewriting.rhs", semio_plugin::surface_name(locale, "Rule right side", "Regel rechte Seite")),
    };
    let view = rule_view(&context.state.rule, &context.state.rule_layout, side, locale);
    let mut marks = view.marks;
    if let Some((explanation, element)) = context.explanation.and_then(|explanation| explanation.element.as_ref().map(|element| (explanation, element))) {
        if view.nodes.iter().any(|node| &node.id == element) || view.edges.iter().any(|edge| &edge.id == element) {
            marks.push(NodeGraphMark { target: element.clone(), tone: NodeGraphMarkTone::Focused, label: Some(outcome::miss_words(explanation, locale)) });
        }
    }
    let selected = !context.selection.is_empty();
    let side_name = if side == RuleSide::Left { "left" } else { "right" };
    let roles: BTreeSet<RuleRole> = context.selection.iter().filter_map(|var| context.state.rule.node(var).map(|node| node.role).or_else(|| context.state.rule.edge(var).map(|edge| edge.role))).collect();
    let role = |id: &str, role: RuleRole, message: Message, icon: &str| choice(&format!("{body}.role.{id}"), message.text(locale), icon, selected, roles.contains(&role), "setRole", &[("role", id)]);
    let mut tools = vec![
        button(&format!("{body}.add"), Message::AddNode.text(locale), "plus", true, "addRuleNode", &[("side", side_name)])?,
        button(&format!("{body}.connected"), Message::AddConnected.text(locale), "git-branch", selected, "addConnectedNode", &[("side", side_name)])?,
        button(&format!("{body}.connect"), Message::ConnectSelected.text(locale), "link", context.selection.len() == 2, "connectSelected", &[("side", side_name)])?,
        role("preserve", RuleRole::Preserve, Message::Preserve, "check")?,
        role("delete", RuleRole::Delete, Message::Delete, "minus")?,
        role("create", RuleRole::Create, Message::Create, "plus")?,
        role("forbid", RuleRole::Forbid, Message::Forbid, "circle-off")?,
    ];
    if side == RuleSide::Left {
        tools.push(button(&format!("{body}.delete"), Message::DeleteOnLeft.text(locale), "trash", selected, "deleteRuleElements", &[("side", "left")])?);
    }
    let toolbar = stack(&format!("{body}.tools"), true, false, tools)?;
    let canvas = Canvas { marks, selection: context.selection.to_vec(), editable: true, domain: RULE_DOMAIN, capabilities_json: Some(INSERT_CAPABILITIES.into()) };
    let surface = graph_surface(surface_id, view.nodes, view.edges, (0.0, 0.0, 1.0), context.config, canvas, name)?;
    let hint = context.state.rule.nodes.is_empty().then(|| line(&format!("{body}.hint"), Message::EmptyRule.text(locale))).transpose()?;
    stack(&format!("{body}.body"), false, true, [toolbar].into_iter().chain(hint).chain([surface]))
}

/// 🟦️ The scene record of one working graph node.
fn working_node(node: &semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphNode) -> NodeGraphNodeRecord {
    let ports = |inbound: bool| node.ports.iter().filter(|port| match port.kind {
        SemioGraphPortKind::In => inbound,
        SemioGraphPortKind::Out => !inbound,
        SemioGraphPortKind::InOut => true,
    }).map(|port| NodeGraphPortRecord { id: format!("{}@{}", node.id.value, port.name), label: Some(port.name.clone()), ..Default::default() }).collect();
    let extent = |value: f64, fallback: f64| if value > 0.0 { value } else { fallback };
    NodeGraphNodeRecord {
        id: node.id.value.clone(),
        label: Some(if node.label.is_empty() { node.id.value.clone() } else { node.label.clone() }),
        x: node.position.x,
        y: node.position.y,
        width: extent(node.width, 120.0),
        height: extent(node.height, 48.0),
        inputs: ports(true),
        outputs: ports(false),
        ..Default::default()
    }
}

fn edge_record(id: &str, source: (&str, Option<&str>), target: (&str, Option<&str>)) -> NodeGraphEdgeRecord {
    NodeGraphEdgeRecord { id: id.to_owned(), source_node_id: source.0.to_owned(), source_port_id: source.1.unwrap_or("out").to_owned(), target_node_id: target.0.to_owned(), target_port_id: target.1.unwrap_or("in").to_owned(), label: None }
}

/// 🕸️ The working graph as scene records.
pub fn working_records(graph: &SemioGraphSnapshot) -> (Vec<NodeGraphNodeRecord>, Vec<NodeGraphEdgeRecord>) {
    let nodes = graph.nodes.iter().map(working_node).collect();
    let edges = graph.edges.iter().map(|edge| edge_record(&edge.id.value, (&edge.source.value, edge.source_port.as_deref()), (&edge.target.value, edge.target_port.as_deref()))).collect();
    (nodes, edges)
}

/// 📏️ The most nodes and edges one canvas draws; a longer scene, all of it marked, would not fit the surface budget of a window.
pub const CANVAS_NODES: usize = 400;
pub const CANVAS_EDGES: usize = 450;

/// 🔭️ The part of a scene a canvas draws.
pub struct ScenePart {
    pub nodes: Vec<NodeGraphNodeRecord>,
    pub edges: Vec<NodeGraphEdgeRecord>,
    pub marks: Vec<NodeGraphMark>,
    pub total: usize,
}

impl ScenePart {
    /// 🗣️ Says how many nodes are drawn when that is not all of them.
    pub fn words(&self, locale: Locale) -> Option<String> {
        (self.nodes.len() < self.total).then(|| Message::ShownPart.fill(locale, &[&self.nodes.len().to_string(), &self.total.to_string()]))
    }
}

/// 🔭️ Keeps the nodes closest to the view in document order, with the edges between them and their marks. Without a saved
/// camera the view is where the scene starts.
pub fn scene_part(mut nodes: Vec<NodeGraphNodeRecord>, mut edges: Vec<NodeGraphEdgeRecord>, mut marks: Vec<NodeGraphMark>, config: &RewritingWindowConfig) -> ScenePart {
    const HALF_VIEW: (f64, f64) = (300.0, 180.0);
    let total = nodes.len();
    if total > CANVAS_NODES {
        let first = nodes.first().map_or((0.0, 0.0), |node| (node.x, node.y));
        let centre = config.camera.as_ref().filter(|camera| camera.zoom > 0.0).map_or(first, |camera| ((HALF_VIEW.0 - camera.x) / camera.zoom, (HALF_VIEW.1 - camera.y) / camera.zoom));
        let mut order: Vec<(f64, usize)> = nodes.iter().enumerate().map(|(index, node)| ((node.x - centre.0).hypot(node.y - centre.1), index)).collect();
        order.select_nth_unstable_by(CANVAS_NODES, |left, right| left.0.total_cmp(&right.0).then(left.1.cmp(&right.1)));
        let kept: BTreeSet<usize> = order[..CANVAS_NODES].iter().map(|(_, index)| *index).collect();
        let mut index = 0..total;
        nodes.retain(|_| index.next().is_some_and(|index| kept.contains(&index)));
    }
    if total > CANVAS_NODES || edges.len() > CANVAS_EDGES {
        let drawn: BTreeSet<&str> = nodes.iter().map(|node| node.id.as_str()).collect();
        edges.retain(|edge| drawn.contains(edge.source_node_id.as_str()) && drawn.contains(edge.target_node_id.as_str()));
        edges.truncate(CANVAS_EDGES);
        let drawn: BTreeSet<&str> = drawn.into_iter().chain(edges.iter().map(|edge| edge.id.as_str())).collect();
        marks.retain(|mark| drawn.contains(mark.target.as_str()));
    }
    ScenePart { nodes, edges, marks, total }
}

/// 🎯️ One mark per element of a match; the selected match is focused. Without a match, the largest partial one.
pub fn match_marks(result: &PreviewResult, selected: Option<usize>, locale: Locale) -> Vec<NodeGraphMark> {
    if let Some(explanation) = result.explanation.as_ref().filter(|_| result.matches.is_empty()) {
        return explanation.partial.nodes.values().chain(explanation.partial.edges.values()).map(|id| NodeGraphMark { target: id.clone(), tone: NodeGraphMarkTone::Matched, label: Some(Message::PartialMark.text(locale).to_owned()) }).collect();
    }
    let mut marks: BTreeMap<&str, bool> = BTreeMap::new();
    for (index, found) in result.matches.iter().enumerate() {
        for id in found.nodes.values().chain(found.edges.values()) {
            *marks.entry(id.as_str()).or_default() |= selected == Some(index);
        }
    }
    marks.into_iter().map(|(id, focused)| {
        let (tone, message) = if focused { (NodeGraphMarkTone::Focused, Message::FocusedMark) } else { (NodeGraphMarkTone::Matched, Message::MatchedMark) };
        NodeGraphMark { target: id.to_owned(), tone, label: Some(message.text(locale).to_owned()) }
    }).collect()
}

fn engine_ports(node: &str, ports: &[Port], inbound: bool) -> Vec<NodeGraphPortRecord> {
    ports.iter().filter(|port| match port.direction {
        PortDirection::In => inbound,
        PortDirection::Out => !inbound,
        PortDirection::Undirected => true,
    }).map(|port| NodeGraphPortRecord { id: format!("{}@{}", node, port.id), label: Some(port.id.clone()), ..Default::default() }).collect()
}

const PROPERTY_SUMMARIES: usize = 8;
const PROPERTY_TEXT: usize = 64;

fn short_text(text: &str) -> String { short_text_limit(text, PROPERTY_TEXT) }

fn short_text_limit(text: &str, limit: usize) -> String {
    let mut chars = text.chars();
    let mut short: String = chars.by_ref().take(limit).map(|c| if c.is_control() { ' ' } else { c }).collect();
    if chars.next().is_some() { short.push('…'); }
    short
}

fn property_summary(target: &Target, label: Option<&str>, property: &str, value: Option<&Value>, locale: Locale) -> String {
    let (kind, id) = match target { Target::Node(id) => (Message::PropertyNode, id), Target::Edge(id) => (Message::PropertyEdge, id) };
    let display = label.filter(|label| !label.is_empty()).unwrap_or(id);
    let prefix = kind.fill(locale, &[&short_text(display), &short_text(property)]);
    let Some(value) = value else { return format!("{prefix}: {}", Message::PropertyRemoved.text(locale)) };
    let value = match value {
        Value::Null => "null".to_owned(),
        Value::Bool(value) => value.to_string(),
        Value::Number(value) => value.to_string(),
        Value::String(value) => format!("\"{}\"", short_text(value)),
        Value::Array(value) if value.len() == 1 => Message::PropertyArrayOne.text(locale).to_owned(),
        Value::Array(value) => Message::PropertyArray.fill(locale, &[&value.len().to_string()]),
        Value::Object(value) if value.len() == 1 => Message::PropertyObjectOne.text(locale).to_owned(),
        Value::Object(value) => Message::PropertyObject.fill(locale, &[&value.len().to_string()]),
    };
    format!("{prefix} = {value}")
}

/// ⏩️ Applies recorded steps to scene records and marks what they added and changed.
pub fn replay(mut nodes: Vec<NodeGraphNodeRecord>, mut edges: Vec<NodeGraphEdgeRecord>, steps: &[std::sync::Arc<Step>], locale: Locale) -> (Vec<NodeGraphNodeRecord>, Vec<NodeGraphEdgeRecord>, Vec<NodeGraphMark>, Vec<String>) {
    if steps.is_empty() {
        return (nodes, edges, Vec::new(), Vec::new());
    }
    let mut node_at: BTreeMap<String, usize> = nodes.iter().enumerate().map(|(index, node)| (node.id.clone(), index)).collect();
    let mut edge_at: BTreeMap<String, usize> = edges.iter().enumerate().map(|(index, edge)| (edge.id.clone(), index)).collect();
    let mut gone_nodes = BTreeSet::new();
    let mut gone_edges = BTreeSet::new();
    let mut added = BTreeSet::new();
    let mut changed = BTreeSet::new();
    let mut summaries = Vec::new();
    let mut omitted = 0usize;
    for effect in steps.iter().flat_map(|step| &step.effects) {
        if let Effect::SetProperty { target, property, value } = effect {
            if summaries.len() < PROPERTY_SUMMARIES {
                let node_label = |id: &str| node_at.get(id).and_then(|index| nodes[*index].label.as_deref()).filter(|label| !label.is_empty());
                let summary = match target {
                    Target::Node(id) => property_summary(target, node_label(id), property, value.as_ref(), locale),
                    Target::Edge(id) => {
                        let label = edge_at.get(id).map(|index| {
                            let edge = &edges[*index];
                            let source = node_label(&edge.source_node_id).unwrap_or(&edge.source_node_id);
                            let destination = node_label(&edge.target_node_id).unwrap_or(&edge.target_node_id);
                            format!("{} → {}", short_text_limit(source, 28), short_text_limit(destination, 28))
                        });
                        property_summary(target, label.as_deref(), property, value.as_ref(), locale)
                    }
                };
                summaries.push(summary);
            } else {
                omitted = omitted.saturating_add(1);
            }
        }
        match effect {
            Effect::CreateNode(node) => {
                let extent = |value: f64, fallback: f64| if value > 0.0 { value } else { fallback };
                gone_nodes.remove(&node.id);
                added.insert(node.id.clone());
                let record = NodeGraphNodeRecord { id: node.id.clone(), label: Some(if node.name.is_empty() { node.id.clone() } else { node.name.clone() }), x: node.x, y: node.y, width: extent(node.width, 120.0), height: extent(node.height, 48.0), inputs: engine_ports(&node.id, &node.ports, true), outputs: engine_ports(&node.id, &node.ports, false), ..Default::default() };
                if let Some(index) = node_at.get(&node.id) { nodes[*index] = record; } else { node_at.insert(node.id.clone(), nodes.len()); nodes.push(record); }
            }
            Effect::DeleteNode(id) => {
                gone_nodes.insert(id.clone());
            }
            Effect::CreateEdge(edge) => {
                gone_edges.remove(&edge.id);
                added.insert(edge.id.clone());
                let record = edge_record(&edge.id, (&edge.source.node, edge.source.port.as_deref()), (&edge.target.node, edge.target.port.as_deref()));
                if let Some(index) = edge_at.get(&edge.id) { edges[*index] = record; } else { edge_at.insert(edge.id.clone(), edges.len()); edges.push(record); }
            }
            Effect::DeleteEdge(id) => {
                gone_edges.insert(id.clone());
            }
            Effect::SetProperty { target: Target::Node(id), .. } | Effect::SetKind { node: id, .. } => {
                changed.insert(id.clone());
            }
            Effect::SetPorts { node, ports } => {
                if let Some(index) = node_at.get(node) {
                    nodes[*index].inputs = engine_ports(node, ports, true);
                    nodes[*index].outputs = engine_ports(node, ports, false);
                }
                changed.insert(node.clone());
            }
            Effect::SetProperty { target: Target::Edge(id), .. } => {
                changed.insert(id.clone());
            }
            Effect::Rename { node, name } => {
                if let Some(index) = node_at.get(node) {
                    nodes[*index].label = Some(name.clone());
                }
                changed.insert(node.clone());
            }
            Effect::Move { node, x, y } => {
                if let Some(index) = node_at.get(node) {
                    (nodes[*index].x, nodes[*index].y) = (*x, *y);
                }
                changed.insert(node.clone());
            }
            Effect::Resize { node, width, height } => {
                if let Some(index) = node_at.get(node) {
                    (nodes[*index].width, nodes[*index].height) = (*width, *height);
                }
                changed.insert(node.clone());
            }
        }
    }
    let mark = |id: &String, tone, message: Message| NodeGraphMark { target: id.clone(), tone, label: Some(message.text(locale).to_owned()) };
    let marks = added.iter().filter(|id| !gone_nodes.contains(*id) && !gone_edges.contains(*id)).map(|id| mark(id, NodeGraphMarkTone::Added, Message::AddedMark))
        .chain(changed.iter().filter(|id| !added.contains(*id) && !gone_nodes.contains(*id) && !gone_edges.contains(*id)).map(|id| mark(id, NodeGraphMarkTone::Matched, Message::ChangedMark)))
        .collect();
    nodes.retain(|node| !gone_nodes.contains(&node.id));
    edges.retain(|edge| !gone_edges.contains(&edge.id) && !gone_nodes.contains(&edge.source_node_id) && !gone_nodes.contains(&edge.target_node_id));
    if omitted > 0 { summaries.push(Message::PropertyMore.fill(locale, &[&omitted.to_string()])); }
    (nodes, edges, marks, summaries)
}

/// 🖼️ The working graph with its matches under the match controls.
pub fn before_canvas(context: &PreviewCanvas<'_>) -> UiAssemblyResult<BuiltNode> {
    let locale = context.locale;
    let body = "trinity-rewriting.before";
    let current = context.preview.view_current(context.state, context.graph);
    let shown = context.preview.shown().filter(|_| current);
    let count = shown.map_or(0, |shown| shown.matches.len());
    let toolbar = stack(&format!("{body}.tools"), true, false, [
        line(&format!("{body}.matches"), &if current || context.preview.shown().is_none() { outcome::match_words(context.preview, locale) } else { Message::Outdated.text(locale).to_owned() })?,
        button(&format!("{body}.previous"), Message::PreviousMatch.text(locale), "chevron-left", count > 0, "selectMatch", &[("to", "previous")])?,
        button(&format!("{body}.next"), Message::NextMatch.text(locale), "chevron-right", count > 0, "selectMatch", &[("to", "next")])?,
        button(&format!("{body}.all"), Message::EveryMatch.text(locale), "layers", current && context.preview.selected.is_some(), "selectMatch", &[("to", "all")])?,
        button(&format!("{body}.rule"), Message::RuleFromSelection.text(locale), "wand-sparkles", !context.selection.is_empty(), "ruleFromSelection", &[])?,
    ])?;
    let (nodes, edges) = working_records(context.graph);
    let marks = shown.map_or_else(Vec::new, |shown| match_marks(shown, context.preview.selected, locale));
    let part = scene_part(nodes, edges, marks, context.config);
    let words = if part.total == 0 { Some(Message::EmptyGraph.text(locale).to_owned()) } else { part.words(locale) };
    let partial = words.map(|words| line(&format!("{body}.part"), &words)).transpose()?;
    let canvas = Canvas { marks: part.marks, selection: context.selection.to_vec(), editable: true, domain: GRAPH_DOMAIN, capabilities_json: Some(WORKING_CAPABILITIES.into()) };
    let surface = graph_surface(TRINITY_REWRITING_PLAY_SURFACE_BEFORE, part.nodes, part.edges, (0.0, 0.0, 1.0), context.config, canvas, semio_plugin::surface_name(locale, "Graph before rewriting", "Graph vor Umschreibung"))?;
    stack(&format!("{body}.body"), false, true, [toolbar].into_iter().chain(partial).chain([surface]))
}

fn preview_status(body: &str, words: &str) -> UiAssemblyResult<BuiltNode> {
    let mut status = line(&format!("{body}.status"), words)?;
    status.accessibility.live = semio_ui_contract::Liveness::Polite;
    Ok(status)
}

/// 🖼️ The rewritten graph at the scrubbed step under its controls and the outcome, whose changing length moves no control.
pub fn after_canvas(context: &PreviewCanvas<'_>) -> UiAssemblyResult<BuiltNode> {
    let locale = context.locale;
    let body = "trinity-rewriting.after";
    let preview = context.preview;
    let current = preview.view_current(context.state, context.graph);
    let shown = preview.shown().filter(|_| current);
    let steps = shown.map_or(0, |shown| shown.steps.len());
    let at = if current { preview.step.map_or(steps, |step| step.min(steps)) } else { 0 };
    let running = preview.busy();
    let apply = crate::editor::rewriting::commands::preview_controls::may_apply(preview, false);
    let mut announcement = line(&format!("{body}.step-announcement"), &preview.scrub_announcement.map_or_else(String::new, |(step, total)| Message::Step.fill(locale, &[&step.to_string(), &total.to_string()])))?;
    if let semio_ui_contract::Component::Text(text) = &mut announcement.component {
        let mut attributes = semio_ui_contract::UiFixedMap::default();
        attributes.try_push(semio_ui_contract::UiText::try_from_str("visuallyHidden").expect("bounded attribute key"), semio_ui_contract::UiText::try_from_str("true").expect("bounded attribute value")).map_err(|_| crate::editor::rewriting::ui::capacity("text attribute admission failed"))?;
        text.data_attributes = Some(attributes);
    }
    announcement.accessibility.live = semio_ui_contract::Liveness::Polite;
    let mut controls = vec![
        announcement,
        line(&format!("{body}.step"), &Message::Step.fill(locale, &[&at.to_string(), &steps.to_string()]))?,
        button(&format!("{body}.previous"), Message::PreviousStep.text(locale), "chevron-left", at > 0, "scrubStep", &[("to", "previous")])?,
        button(&format!("{body}.next"), Message::NextStep.text(locale), "chevron-right", at < steps, "scrubStep", &[("to", "next")])?,
        button(&format!("{body}.latest"), Message::LatestStep.text(locale), "skip-forward", current && preview.step.is_some(), "scrubStep", &[("to", "latest")])?,
        button(&format!("{body}.cancel"), Message::Cancel.text(locale), "square", running, "cancelPreview", &[])?,
        button(&format!("{body}.restart"), Message::Restart.text(locale), "rotate-cw", !running, "restartPreview", &[])?,
        button(&format!("{body}.apply"), Message::Apply.text(locale), "check", current && crate::editor::rewriting::commands::preview_controls::apply_answers(preview), "applyRewrite", &[])?,
    ];
    if current && apply == Err(Message::ApplyNeedsConfirmation) {
        controls.push(button(&format!("{body}.confirm"), Message::ApplyUnfinished.text(locale), "triangle-alert", true, "applyRewrite", &[("confirmed", "true")])?);
    }
    let toolbar = stack(&format!("{body}.tools"), true, false, controls)?;
    let (nodes, edges) = working_records(context.graph);
    let (nodes, edges, marks, summaries) = replay(nodes, edges, if current { preview.displayed_steps() } else { &[] }, locale);
    let part = scene_part(nodes, edges, marks, context.config);
    let words = [Some(if current || preview.shown().is_none() { outcome::status_words(preview, locale) } else { Message::Outdated.text(locale).to_owned() }), part.words(locale)].into_iter().flatten().collect::<Vec<_>>().join(" ");
    let status = preview_status(body, &words)?;
    let canvas = Canvas { marks: part.marks, selection: context.selection.to_vec(), editable: false, domain: GRAPH_DOMAIN, capabilities_json: Some(VIEW_CAPABILITIES.into()) };
    let surface = graph_surface(TRINITY_REWRITING_PLAY_SURFACE_AFTER, part.nodes, part.edges, (0.0, 0.0, 1.0), context.config, canvas, semio_plugin::surface_name(locale, "Graph after rewriting", "Graph nach Umschreibung"))?;
    let changes = summaries.iter().enumerate().map(|(index, summary)| line(&format!("{body}.property.{index}"), summary)).collect::<UiAssemblyResult<Vec<_>>>()?;
    stack(&format!("{body}.body"), false, true, [toolbar, status].into_iter().chain(changes).chain([surface]))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
