//! 🎲️ Projects rewriting rule records into the shared directed board scene.

use std::fmt::{self, Write};

use crate::viewer::rewriting::rule_views::RuleView;
use semio_framework_pack_json::{json, write_value, Value};
use semio_ui_scene::SCENE_JSON_PAYLOAD_MAX_BYTES;
use semio_plugin::Board2dScene;
use semio_os_infinite_board_schema::{BoardDescriptorCensus, BOARD_DESCRIPTOR_MAX_ENTITY_ID_BYTES, BOARD_DESCRIPTOR_MAX_ITEMS};

#[path = "record_pages.rs"]
mod record_pages;

/// 🔑️ Encodes a node and port without ambiguity, including unicode and delimiter characters.
pub fn board_handle_id(node: &str, port: &str) -> String { format!("r{}:{node}{port}", node.len()) }

/// 🔌️ Gives the reserved synthetic endpoint for an incoming or outgoing bare node.
pub fn board_wildcard_handle_id(node: &str, incoming: bool) -> String { format!("{}{len}:{node}", if incoming { "s" } else { "r" }, len = node.len()) }

fn port_name<'a>(node: &str, port: &'a str) -> &'a str {
    port.strip_prefix(node).and_then(|suffix| suffix.strip_prefix('@')).unwrap_or(port)
}

fn directional_handle_id(node: &str, port: &str, incoming: bool, split: bool) -> String {
    if port.is_empty() { board_wildcard_handle_id(node, incoming) }
    else if incoming && split { format!("s{}:{node}{port}", node.len()) }
    else { board_handle_id(node, port) }
}

/// 🔓️ Decodes a board handle into its node and port.
pub fn board_handle_parts(id: &str) -> Option<(&str, &str)> {
    let incoming = id.starts_with('s');
    let (length, rest) = id.strip_prefix(if incoming { 's' } else { 'r' })?.split_once(':')?;
    if length.is_empty() || (length.len() > 1 && length.starts_with('0')) || !length.bytes().all(|byte| byte.is_ascii_digit()) { return None; }
    let length: usize = length.parse().ok()?;
    let node = rest.get(..length)?; let port = rest.get(length..)?;
    Some((node, port))
}

/// 🧮️ Counts every handle the snapshot writes, including the two wildcard anchors.
fn node_census(node: &semio_plugin::NodeGraphNodeRecord) -> BoardDescriptorCensus {
    let node_id_bytes = node.id.len();
    let handle_base = node_id_bytes.saturating_add(node_id_bytes.max(1).ilog10() as usize + 3);
    let mut census = BoardDescriptorCensus { items: 3, entity_id_bytes: node_id_bytes.saturating_add(handle_base.saturating_mul(2)) };
    let mut ports = std::collections::HashSet::new();
    for column in [&node.inputs, &node.outputs] {
        for port in column {
            let name = port_name(&node.id, &port.id);
            if !name.is_empty() && ports.insert(name) {
                census.items = census.items.saturating_add(1);
                census.entity_id_bytes = census.entity_id_bytes.saturating_add(handle_base).saturating_add(name.len());
            }
        }
        ports.clear();
    }
    census
}

fn edge_census(edge: &semio_plugin::NodeGraphEdgeRecord) -> BoardDescriptorCensus {
    BoardDescriptorCensus { items: 1, entity_id_bytes: edge.id.len() }
}

fn board_records_fit(nodes: &[semio_plugin::NodeGraphNodeRecord], edges: &[semio_plugin::NodeGraphEdgeRecord]) -> bool {
    nodes.iter().map(node_census).chain(edges.iter().map(edge_census))
        .try_fold(BoardDescriptorCensus::default(), |total, next| total.checked_add(next).filter(|sum| sum.admits())).is_some()
}

struct BoardJson {
    text: String,
    ceiling: usize,
}

impl Write for BoardJson {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        if text.len() > self.ceiling - self.text.len() { return Err(fmt::Error); }
        self.text.push_str(text);
        Ok(())
    }
}

impl BoardJson {
    fn rows(&mut self, rows: impl IntoIterator<Item = Option<Value>>) -> Option<()> {
        for (index, row) in rows.into_iter().enumerate() {
            if index > 0 { self.write_char(',').ok()?; }
            write_value(&row?, self).ok()?;
        }
        Some(())
    }
}


struct BoardRows<'a> {
    marks: std::collections::BTreeMap<&'a str, (Option<&'a semio_ui_scene::NodeGraphMark>, Option<&'a semio_ui_scene::NodeGraphMark>)>,
    split: std::collections::HashSet<(&'a str, &'a str)>,
    directed_edges: &'a std::collections::BTreeSet<String>,
    interactive: bool,
    ceiling: usize,
}

impl<'a> BoardRows<'a> {
    fn new(view: &'a RuleView, interactive: bool, ceiling: usize) -> Self {
        let mut marks = std::collections::BTreeMap::new();
        for mark in &view.marks {
            let entry = marks.entry(mark.target.as_str()).or_insert((None, None));
            if mark.tone == semio_ui_scene::NodeGraphMarkTone::Focused {
                entry.1 = Some(mark);
            } else {
                entry.0 = Some(mark);
            }
        }
        let mut split = std::collections::HashSet::new();
        for node in &view.nodes {
            let inputs: std::collections::HashSet<&str> = node.inputs.iter().map(|port| port_name(&node.id, &port.id)).collect();
            for port in &node.outputs {
                let port = port_name(&node.id, &port.id);
                if !port.is_empty() && inputs.contains(port) { split.insert((node.id.as_str(), port)); }
            }
        }
        Self { marks, split, directed_edges: &view.directed_edges, interactive, ceiling }
    }

    fn handle_id(&self, node: &str, port: &str, incoming: bool) -> String {
        let port = port_name(node, port);
        directional_handle_id(node, port, incoming, self.split.contains(&(node, port)))
    }

    fn decoration(&self, id: &str, title: Option<&str>) -> Option<(&'static str, Option<String>)> {
        let (role, focus) = self.marks.get(id).copied().unwrap_or((None, None));
        let tone = focus.or(role).map_or("kept", |mark| mark.tone.code());
        let role_label = role.and_then(|mark| mark.label.as_deref()).filter(|label| !label.is_empty());
        let title = title.filter(|title| !title.is_empty());
        let bytes = title.map_or(0, str::len).saturating_add(role_label.map_or(0, str::len));
        if bytes > self.ceiling { return None; }
        let text = match (title, role_label) {
            (Some(title), Some(label)) => Some(format!("{title} · {label}")),
            (title, label) => title.or(label).map(str::to_owned),
        };
        Some((tone, text))
    }

    fn node(&self, node: &semio_plugin::NodeGraphNodeRecord) -> Option<Value> {
        let (kind, text) = self.decoration(&node.id, node.label.as_deref().or(Some(node.id.as_str())))?;
        let count = node.inputs.len().max(node.outputs.len()).max(1);
        let mut label_bytes = text.as_ref().map_or(0, String::len);
        let mut handle = |port: &semio_plugin::NodeGraphPortRecord, incoming: bool, i: usize| {
            let label = port.label.as_deref().filter(|label| !label.is_empty());
            label_bytes = label_bytes.saturating_add(label.map_or(0, str::len));
            if label_bytes > self.ceiling { return None; }
            let p = port_name(&node.id, &port.id);
            let id = self.handle_id(&node.id, &port.id, incoming);
            let angle = (if incoming { std::f64::consts::PI } else { 0.0 }) + if p.is_empty() { 0.65 } else { (i as f64 + 0.5) / count as f64 * 0.7 - 0.35 };
            Some(json!({ "id": id, "locked": !self.interactive, "handleKind": if incoming { "input" } else { "output" }, "label": label, "angle": angle, "radius": 3.0 }))
        };
        let mut handles = Vec::new();
        for (column, incoming) in [(&node.inputs, true), (&node.outputs, false)] {
            for (index, port) in column.iter().enumerate() {
                handles.push(handle(port, incoming, index)?);
            }
        }
        handles.push(json!({ "id": board_wildcard_handle_id(&node.id, true), "locked": !self.interactive, "handleKind": "input", "angle": std::f64::consts::PI + 0.65, "radius": 3.0 }));
        handles.push(json!({ "id": board_wildcard_handle_id(&node.id, false), "locked": !self.interactive, "handleKind": "output", "angle": 0.65, "radius": 3.0 }));
        let mut ids = std::collections::HashSet::new();
        handles.retain(|handle| handle.get("id").and_then(Value::as_str).is_some_and(|id| ids.insert(id.to_owned())));
        Some(json!({ "id": node.id, "locked": !self.interactive, "nodeKind": kind, "shape": "rectangle", "x": node.x, "y": node.y, "width": node.width, "height": node.height, "text": text, "handles": handles }))
    }

    fn edge(&self, edge: &semio_plugin::NodeGraphEdgeRecord) -> Option<Value> {
        let (tone, label) = self.decoration(&edge.id, edge.label.as_deref())?;
        let kind = format!("{tone}-{}", if self.directed_edges.contains(&edge.id) { "directed" } else { "undirected" });
        let endpoint = |node: &str, port: &str, incoming: bool| directional_handle_id(node, port, incoming, self.split.contains(&(node, port)));
        Some(json!({ "id": edge.id, "locked": !self.interactive, "edgeKind": kind, "source": if edge.source_port_id.is_empty() { board_wildcard_handle_id(&edge.source_node_id, false) } else { endpoint(&edge.source_node_id, &edge.source_port_id, false) }, "target": if edge.target_port_id.is_empty() { board_wildcard_handle_id(&edge.target_node_id, true) } else { endpoint(&edge.target_node_id, &edge.target_port_id, true) }, "label": label }))
    }
}

/// 🔎️ Collects exactly the handle identities emitted for the admitted nodes.
pub fn board_physical_handle_ids(view: &RuleView) -> std::collections::HashSet<String> {
    let rows = BoardRows::new(view, false, usize::MAX);
    let mut ids = std::collections::HashSet::new();
    for node in &view.nodes {
        ids.insert(board_wildcard_handle_id(&node.id, true));
        ids.insert(board_wildcard_handle_id(&node.id, false));
        for (column, incoming) in [(&node.inputs, true), (&node.outputs, false)] {
            for port in column { ids.insert(rows.handle_id(&node.id, &port.id, incoming)); }
        }
    }
    ids
}

const BOARD_NODE_FRAME: &str = r#"{"schema":"board.ports.directed.v1","linkPolicy":"multigraph","nodes":["#;
const BOARD_EDGE_FRAME: &str = r#"],"edges":["#;
const BOARD_END_FRAME: &str = r#"],"meta":{"kindCatalogs":{"nodes":[],"handles":[],"edges":[],"wires":[]},"kindCompatibility":[]}}"#;

struct CountedJson {
    bytes: usize,
    ceiling: usize,
}

impl Write for CountedJson {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        self.bytes = self.bytes.checked_add(value.len()).filter(|bytes| *bytes <= self.ceiling).ok_or(fmt::Error)?;
        Ok(())
    }
}

fn record_weight(census: BoardDescriptorCensus, ceiling: usize, encode: impl FnOnce() -> Option<Value>) -> Option<record_pages::RecordWeight> {
    if !census.admits() { return None; }
    let mut count = CountedJson { bytes: 0, ceiling };
    write_value(&encode()?, &mut count).ok()?;
    Some(record_pages::RecordWeight { items: census.items, entity_id_bytes: census.entity_id_bytes, payload_bytes: count.bytes })
}

/// 📑️ A deterministic Board page with the counts of records that cannot fit even on their own.
pub struct BoardRecordPage {
    pub view: RuleView,
    pub index: usize,
    pub pages: usize,
    pub unavailable_nodes: usize,
    pub unavailable_edges: usize,
}

/// 📚️ Builds a bounded page in source order, preserving authored positions and each edge's endpoints and identity.
pub fn board_record_page(view: RuleView, requested_page: usize) -> BoardRecordPage {
    board_record_page_with_ceiling(view, requested_page, SCENE_JSON_PAYLOAD_MAX_BYTES)
}

/// 🖊️ Builds a bounded editable page using the exact interactive snapshot weights.
pub fn editable_board_record_page(view: RuleView, requested_page: usize) -> BoardRecordPage {
    board_record_page_with_mode(view, requested_page, SCENE_JSON_PAYLOAD_MAX_BYTES, true)
}

fn board_record_page_with_ceiling(view: RuleView, requested_page: usize, ceiling: usize) -> BoardRecordPage {
    board_record_page_with_mode(view, requested_page, ceiling, false)
}

fn board_record_page_with_mode(mut view: RuleView, requested_page: usize, ceiling: usize, interactive: bool) -> BoardRecordPage {
    let limits = record_pages::RecordWeight {
        items: BOARD_DESCRIPTOR_MAX_ITEMS,
        entity_id_bytes: BOARD_DESCRIPTOR_MAX_ENTITY_ID_BYTES,
        payload_bytes: ceiling.saturating_sub(BOARD_NODE_FRAME.len() + BOARD_EDGE_FRAME.len() + BOARD_END_FRAME.len()),
    };
    let rows = BoardRows::new(&view, interactive, limits.payload_bytes);
    let indices: std::collections::HashMap<&str, usize> = view.nodes.iter().enumerate().map(|(index, node)| (node.id.as_str(), index)).collect();
    let nodes: Vec<_> = view.nodes.iter().map(|node| record_weight(node_census(node), limits.payload_bytes, || rows.node(node))).collect();
    let edges: Vec<_> = view.edges.iter().map(|edge| Some(record_pages::WeightedEdge {
        source: *indices.get(edge.source_node_id.as_str())?,
        target: *indices.get(edge.target_node_id.as_str())?,
        weight: record_weight(edge_census(edge), limits.payload_bytes, || rows.edge(edge))?,
    })).collect();
    let plan = record_pages::plan_record_page(&nodes, &edges, limits, requested_page);
    let mut nodes = plan.nodes.into_iter().peekable();
    let mut edges = plan.edges.into_iter().peekable();
    let mut index = 0;
    view.nodes.retain(|_| {
        let keep = nodes.peek() == Some(&index);
        if keep { nodes.next(); }
        index += 1;
        keep
    });
    index = 0;
    view.edges.retain(|_| {
        let keep = edges.peek() == Some(&index);
        if keep { edges.next(); }
        index += 1;
        keep
    });
    let edge_ids: std::collections::HashSet<&str> = view.edges.iter().map(|edge| edge.id.as_str()).collect();
    let node_ids: std::collections::HashSet<&str> = view.nodes.iter().map(|node| node.id.as_str()).collect();
    view.marks.retain(|mark| node_ids.contains(mark.target.as_str()) || edge_ids.contains(mark.target.as_str()));
    view.directed_edges.retain(|id| edge_ids.contains(id.as_str()));
    BoardRecordPage { view, index: plan.index, pages: plan.pages, unavailable_nodes: plan.unavailable_nodes, unavailable_edges: plan.unavailable_edges }
}

/// 🖼️ Builds a board scene while bounding the exact escaped snapshot bytes.
pub fn board_scene(view: RuleView, camera_json: String, interactive: bool) -> Option<Board2dScene> {
    board_scene_with_ceiling(&view, camera_json, interactive, SCENE_JSON_PAYLOAD_MAX_BYTES)
}

/// 🧩️ Serializes a complete read-only board once when it fits both descriptor budgets.
pub fn uncropped_board_scene(view: &RuleView, camera_json: String) -> Option<Board2dScene> {
    if !board_records_fit(&view.nodes, &view.edges) { return None; }
    board_scene_with_ceiling(view, camera_json, false, SCENE_JSON_PAYLOAD_MAX_BYTES)
}

/// 🖊️ Serializes a complete editable board only when its descriptor and payload fit.
pub fn uncropped_editable_board_scene(view: &RuleView, camera_json: String) -> Option<Board2dScene> {
    if !board_records_fit(&view.nodes, &view.edges) { return None; }
    board_scene_with_ceiling(view, camera_json, true, SCENE_JSON_PAYLOAD_MAX_BYTES)
}

fn board_scene_with_ceiling(view: &RuleView, camera_json: String, interactive: bool, ceiling: usize) -> Option<Board2dScene> {
    let rows = BoardRows::new(view, interactive, ceiling);
    let mut snapshot = BoardJson { text: String::new(), ceiling };
    snapshot.write_str(BOARD_NODE_FRAME).ok()?;
    snapshot.rows(view.nodes.iter().map(|node| rows.node(node)))?;
    snapshot.write_str(BOARD_EDGE_FRAME).ok()?;
    snapshot.rows(view.edges.iter().map(|edge| rows.edge(edge)))?;
    snapshot.write_str(BOARD_END_FRAME).ok()?;
    let mut scene = Board2dScene::base(snapshot.text, camera_json, interactive);
    let colors = [("kept","#75818f"),("added","#16864a"),("removed","#bd3c3c"),("forbidden","#a35a12"),("focused","#4169c1"),("matched","#16818c"),("muted","#858585")];
    let node_kinds: Vec<Value> = colors.iter().map(|(id,color)| json!({ "id": id, "shape": "rectangle", "color": color })).collect();
    let edge_kinds: Vec<Value> = colors.iter().flat_map(|(id,color)| [json!({ "id": format!("{id}-directed"), "color": color, "directed": true, "targetTip": "arrow" }), json!({ "id": format!("{id}-undirected"), "color": color, "directed": false, "targetTip": "none" })]).collect();
    scene.glyph_catalogs_json = json!({ "nodeKinds": node_kinds, "edgeKinds": edge_kinds, "handleKinds": [{ "id": "input", "color": "#75818f" }, { "id": "output", "color": "#75818f" }], "wireKinds": [] }).to_string();
    scene.selectable_nodes = interactive; scene.selectable_edges = interactive; scene.selectable_handles = interactive;
    Some(scene)
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_plugin::{NodeGraphNodeRecord, NodeGraphPortRecord, NodeGraphEdgeRecord};
    #[test]
    fn board_payload_ceiling_counts_complete_escaped_utf8_bytes() {
        let fixture = semio_framework_pack_json::parse(include_str!("payload-limit.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let label = fixture.get("label").unwrap().as_str().unwrap();
        let make_view = || RuleView {
            nodes: vec![NodeGraphNodeRecord { id: "n".into(), label: Some(label.into()), x: 0.0, y: 0.0, width: 40.0, height: 24.0, ..Default::default() }],
            edges: Vec::new(), marks: Vec::new(), directed_edges: Default::default(),
        };
        let scene = board_scene(make_view(), "{}".into(), true).unwrap();
        let snapshot = semio_framework_pack_json::parse(&scene.snapshot_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        assert_eq!(snapshot.get("nodes").unwrap().as_array().unwrap()[0].get("text").unwrap().as_str(), Some(label));
        let quoted = json!(label).to_string();
        assert_eq!(quoted.len(), fixture.get("escapedLabelBytes").unwrap().as_u64().unwrap() as usize);
        let exact = scene.snapshot_json.len();
        let fitted = board_scene_with_ceiling(&make_view(), "{}".into(), true, exact).unwrap();
        assert_eq!(fitted.snapshot_json, scene.snapshot_json);
        assert!(board_scene_with_ceiling(&make_view(), "{}".into(), true, exact - 1).is_none());
    }

    #[test]
    fn physical_handles_match_the_serialized_node_after_port_changes() {
        let rows: serde_json::Value = serde_json::from_str(include_str!("physical-handles.json")).unwrap();
        for row in rows.as_array().unwrap() {
            let ports = |name: &str| row[name].as_array().unwrap().iter().map(|port| NodeGraphPortRecord { id: format!("a@{}", port.as_str().unwrap()), ..Default::default() }).collect();
            let view = RuleView { nodes: vec![NodeGraphNodeRecord { id: "a".into(), inputs: ports("inputs"), outputs: ports("outputs"), ..Default::default() }], ..Default::default() };
            let actual = board_physical_handle_ids(&view);
            let scene = board_scene(view, "{}".into(), true).unwrap();
            let snapshot: serde_json::Value = serde_json::from_str(&scene.snapshot_json).unwrap();
            let encoded: std::collections::HashSet<String> = snapshot["nodes"][0]["handles"].as_array().unwrap().iter().map(|handle| handle["id"].as_str().unwrap().to_owned()).collect();
            assert_eq!(actual, encoded);
            for id in row["present"].as_array().unwrap() { assert!(actual.contains(id.as_str().unwrap())); }
            for id in row["absent"].as_array().unwrap() { assert!(!actual.contains(id.as_str().unwrap())); }
        }
    }

    #[test]
    fn handles_round_trip_unicode_and_delimiters() {
        for (node,port) in [("a@b:ä", "*out"), ("a", ""), ("a", "in")] {
            let id = board_handle_id(node,port);
            assert_eq!(board_handle_parts(&id), Some((node,port)));
        }
        let incoming = board_wildcard_handle_id("a:ä", true);
        let outgoing = board_wildcard_handle_id("a:ä", false);
        assert_ne!(incoming, outgoing);
        assert_eq!(board_handle_parts(&incoming), Some(("a:ä", "")));
        assert_eq!(board_handle_parts(&outgoing), Some(("a:ä", "")));
        assert_eq!(board_handle_parts("r01:abc"), None);
        assert_eq!(board_handle_parts("s01:abc"), None);
        assert_eq!(board_handle_parts("s1:äx"), None);
        assert_eq!(board_handle_parts("s2:äx"), Some(("ä", "x")));
    }
    #[test]
    fn portless_ring_resolves_synthetic_handles() {
        let mut view = RuleView::default();
        for id in ["a", "b", "c"] { view.nodes.push(NodeGraphNodeRecord { id: id.into(), width: 40.0, height: 40.0, ..Default::default() }); }
        for (id,source,target) in [("ab","a","b"),("bc","b","c"),("ca","c","a")] {
            view.directed_edges.insert(id.into());
            view.edges.push(NodeGraphEdgeRecord { id: id.into(), source_node_id: source.into(), source_port_id: String::new(), target_node_id: target.into(), target_port_id: String::new(), label: None });
        }
        let scene = board_scene(view, "{}".into(), true).unwrap();
        let snapshot: semio_os_infinite_board_schema::BoardSnapshot = semio_framework_pack_json::from_json_str(&scene.snapshot_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let ids: std::collections::BTreeSet<_> = snapshot.nodes.iter().flat_map(|node| node.handles.as_ref().unwrap().iter().map(|handle| handle.id.as_str())).collect();
        assert_eq!(snapshot.edges.len(), 3);
        for edge in &snapshot.edges { assert!(ids.contains(edge.source.as_deref().unwrap())); assert!(ids.contains(edge.target.as_deref().unwrap())); }
    }
    #[test]
    fn bidirectional_ports_have_distinct_endpoints_and_decode() {
        let expected: serde_json::Value = serde_json::from_str(include_str!("bidirectional.json")).unwrap();
        let mut view = RuleView::default();
        for node in expected["nodes"].as_array().unwrap() {
            let id = node["id"].as_str().unwrap();
            let ports = |key: &str| node[key].as_array().unwrap().iter().map(|port| NodeGraphPortRecord { id: format!("{id}@{}", port.as_str().unwrap()), ..Default::default() }).collect();
            view.nodes.push(NodeGraphNodeRecord { id: id.into(), width: 40.0, height: 40.0, inputs: ports("inputs"), outputs: ports("outputs"), ..Default::default() });
        }
        view.nodes[0].inputs[0].label = Some("shared: socket → plug (ANY, FREE)".into());
        let census: Vec<_> = view.nodes.iter().map(node_census).collect();
        for (id, source, source_port, target, target_port) in [("ba", "b", "out", "a", "shared"), ("ac", "a", "shared", "c", "in")] {
            view.edges.push(NodeGraphEdgeRecord { id: id.into(), source_node_id: source.into(), source_port_id: source_port.into(), target_node_id: target.into(), target_port_id: target_port.into(), label: None });
        }
        let scene = board_scene(view, "{}".into(), true).unwrap();
        let snapshot: semio_os_infinite_board_schema::BoardSnapshot = semio_framework_pack_json::from_json_str(&scene.snapshot_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let ids: std::collections::BTreeSet<_> = snapshot.nodes.iter().flat_map(|node| node.handles.as_ref().unwrap().iter().map(|handle| handle.id.as_str())).collect();
        for (node, expected) in snapshot.nodes.iter().zip(census) {
            let handles = node.handles.as_ref().unwrap();
            assert_eq!(expected.items, 1 + handles.len());
            assert_eq!(expected.entity_id_bytes, node.id.len() + handles.iter().map(|handle| handle.id.len()).sum::<usize>());
        }
        let actual: serde_json::Value = serde_json::from_str(&scene.snapshot_json).unwrap();
        for (index, edge) in expected["edges"].as_array().unwrap().iter().enumerate() {
            for key in ["id", "source", "target"] { assert_eq!(actual["edges"][index][key], edge[key]); }
            for key in ["source", "target"] { assert!(ids.contains(edge[key].as_str().unwrap())); }
        }
        let handles = actual["nodes"][0]["handles"].as_array().unwrap();
        for (id, kind) in [("s1:ashared", "input"), ("r1:ashared", "output")] {
            assert_eq!(handles.iter().filter(|handle| handle["id"] == id && handle["handleKind"] == kind).count(), 1);
        }
        assert!(handles.iter().any(|handle| handle["id"] == "s1:ashared" && handle["label"] == "shared: socket → plug (ANY, FREE)"));
        assert!(handles.iter().filter(|handle| handle["id"] == "s1:a" || handle["id"] == "r1:a").all(|handle| handle["label"].is_null()));
        assert_eq!(board_handle_parts("s1:ashared"), Some(("a", "shared")));
        assert_eq!(board_handle_parts("r1:ashared"), Some(("a", "shared")));
    }
    #[test]
    fn preserves_directed_cycle_and_positions() {
        let expected: serde_json::Value = serde_json::from_str(include_str!("cycle.json")).unwrap();
        let mut view = RuleView::default();
        for node in expected["nodes"].as_array().unwrap() {
            let id = node["id"].as_str().unwrap();
            view.nodes.push(NodeGraphNodeRecord { id: id.into(), x: node["x"].as_f64().unwrap(), y: node["y"].as_f64().unwrap(), width: 40.0, height: 40.0, inputs: vec![NodeGraphPortRecord { id: format!("{id}@in"), ..Default::default() }], outputs: vec![NodeGraphPortRecord { id: format!("{id}@out"), ..Default::default() }], ..Default::default() });
        }
        for edge in expected["edges"].as_array().unwrap() {
            let source = edge["source"].as_str().unwrap(); let target = edge["target"].as_str().unwrap();
            view.edges.push(NodeGraphEdgeRecord { id: edge["id"].as_str().unwrap().into(), source_node_id: source.split_once('@').unwrap().0.into(), source_port_id: "out".into(), target_node_id: target.split_once('@').unwrap().0.into(), target_port_id: "in".into(), label: edge["label"].as_str().map(str::to_owned) });
        }
        view.directed_edges.insert("ab".into());
        let scene = board_scene(view, r#"{"x":0,"y":0,"zoom":1}"#.into(), false).unwrap();
        let decoded: semio_os_infinite_board_schema::BoardSnapshot = semio_framework_pack_json::from_json_str(&scene.snapshot_json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("board decoder accepts projected graph");
        assert_eq!(decoded.nodes.len(), 3);
        assert_eq!(decoded.edges.len(), 3);
        assert_eq!(decoded.edges[0].label.as_deref(), expected["edges"][0]["label"].as_str());
        assert!(decoded.edges[1].label.is_none());
        assert!(decoded.nodes.iter().all(|node| node.locked == Some(true) && node.handles.as_ref().unwrap().iter().all(|handle| handle.locked == Some(true))));
        assert!(decoded.edges.iter().all(|edge| edge.locked == Some(true)));
        for node in &decoded.nodes { let handles = node.handles.as_ref().unwrap(); for incoming in [true, false] { let id = board_wildcard_handle_id(&node.id, incoming); assert!(handles.iter().any(|handle| handle.id == id)); } }
        let actual: serde_json::Value = serde_json::from_str(&scene.snapshot_json).unwrap();
        for (i,node) in expected["nodes"].as_array().unwrap().iter().enumerate() { for key in ["id","x","y"] { assert_eq!(actual["nodes"][i][key],node[key]); } }
        for (i,edge) in expected["edges"].as_array().unwrap().iter().enumerate() { assert_eq!(actual["edges"][i]["id"], edge["id"]); for key in ["source","target"] { let (node,port) = edge[key].as_str().unwrap().split_once('@').unwrap(); assert_eq!(actual["edges"][i][key].as_str(), Some(board_handle_id(node,port).as_str())); } }
        assert_eq!(actual["edges"][0]["edgeKind"], "kept-directed");
        assert_eq!(actual["edges"][1]["edgeKind"], "kept-undirected");
        let catalog: serde_json::Value = serde_json::from_str(&scene.glyph_catalogs_json).unwrap();
        assert!(catalog["edgeKinds"].as_array().unwrap().iter().any(|kind| kind["id"] == "kept-directed" && kind["targetTip"] == "arrow"));
        assert!(catalog["edgeKinds"].as_array().unwrap().iter().any(|kind| kind["id"] == "kept-undirected" && kind["targetTip"] == "none"));
        assert!(!scene.interactive);
    }
    #[test]
    fn exact_encoded_board_pages_visit_every_coincident_edge() {
        let fixture = semio_framework_pack_json::parse(include_str!("record-pages.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let nodes = fixture.get("nodes").and_then(Value::as_array).unwrap()[..2].iter().map(|row| NodeGraphNodeRecord {
            id: row.get("id").and_then(Value::as_str).unwrap().to_owned(),
            x: 21.0,
            y: -7.0,
            width: 120.0,
            height: 48.0,
            ..Default::default()
        }).collect::<Vec<_>>();
        let mut edges = Vec::new();
        for row in &fixture.get("edges").and_then(Value::as_array).unwrap()[..4] {
            edges.push(NodeGraphEdgeRecord {
                id: row.get("id").and_then(Value::as_str).unwrap().to_owned(),
                source_node_id: row.get("source").and_then(Value::as_str).unwrap().to_owned(),
                source_port_id: String::new(),
                target_node_id: row.get("target").and_then(Value::as_str).unwrap().to_owned(),
                target_port_id: String::new(),
                label: Some("\\\"Shared 環".repeat(12)),
            });
        }
        let directed_edges = edges.iter().map(|edge| edge.id.clone()).collect();
        let camera = r#"{"x":21,"y":-7,"zoom":1}"#.to_owned();
        let sample = RuleView { nodes: nodes.clone(), edges: edges[..2].to_vec(), directed_edges: std::collections::BTreeSet::new(), ..Default::default() };
        let limit = board_scene(sample, camera.clone(), false).unwrap().snapshot_json.len();
        let full = RuleView { nodes, edges, directed_edges, ..Default::default() };
        let first = board_record_page_with_ceiling(full.clone(), 0, limit);
        assert!(first.pages > 1);
        let mut admitted = Vec::new();
        for index in 0..first.pages {
            let page = board_record_page_with_ceiling(full.clone(), index, limit);
            assert_eq!(page.pages, first.pages);
            assert_eq!(page.index, index);
            assert_eq!((page.unavailable_nodes, page.unavailable_edges), (0, 0));
            assert!(page.view.nodes.iter().all(|node| (node.x, node.y) == (21.0, -7.0)));
            for edge in &page.view.edges {
                assert!(page.view.nodes.iter().any(|node| node.id == edge.source_node_id));
                assert!(page.view.nodes.iter().any(|node| node.id == edge.target_node_id));
                admitted.push(edge.id.clone());
            }
            assert!(board_scene_with_ceiling(&page.view, camera.clone(), false, limit).is_some());
        }
        assert_eq!(admitted, full.edges.iter().map(|edge| edge.id.clone()).collect::<Vec<_>>());
    }

}
