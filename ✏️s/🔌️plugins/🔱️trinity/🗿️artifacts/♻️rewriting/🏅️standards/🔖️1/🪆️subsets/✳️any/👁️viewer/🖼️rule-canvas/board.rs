//! 🎲️ Projects rewriting rule records into the shared directed board scene.

use crate::viewer::rewriting::rule_views::RuleView;
use semio_framework_pack_json::{json, Value};
use semio_plugin::Board2dScene;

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

/// 🖼️ Builds a board scene from a rule view, preserving directed endpoints and authored ids.
pub fn board_scene(view: RuleView, camera_json: String, interactive: bool) -> Board2dScene {
    let mut marks = std::collections::BTreeMap::new();
    for mark in &view.marks {
        let entry = marks.entry(mark.target.as_str()).or_insert((None, None));
        if mark.tone == semio_ui_scene::NodeGraphMarkTone::Focused { entry.1 = Some(mark); } else { entry.0 = Some(mark); }
    }
    let decoration = |id: &str, title: &str| {
        let (role, focus) = marks.get(id).copied().unwrap_or((None, None));
        let tone = focus.or(role).map_or("kept", |mark| mark.tone.code());
        let text = role.and_then(|mark| mark.label.as_ref()).map_or_else(|| title.to_owned(), |label| format!("{title} · {label}"));
        (tone, text)
    };
    let mut split = std::collections::HashSet::new();
    for node in &view.nodes {
        let inputs: std::collections::HashSet<&str> = node.inputs.iter().map(|port| port_name(&node.id, &port.id)).collect();
        for port in &node.outputs {
            let port = port_name(&node.id, &port.id);
            if !port.is_empty() && inputs.contains(port) { split.insert((node.id.as_str(), port)); }
        }
    }
    let nodes: Vec<Value> = view.nodes.iter().map(|node| {
        let (kind, text) = decoration(&node.id, node.label.as_deref().unwrap_or(&node.id));
        let count = node.inputs.len().max(node.outputs.len()).max(1);
        let handle = |port: &semio_plugin::NodeGraphPortRecord, incoming: bool, i: usize| {
            let p = port_name(&node.id, &port.id);
            let id = directional_handle_id(&node.id, p, incoming, split.contains(&(node.id.as_str(), p)));
            let angle = (if incoming { std::f64::consts::PI } else { 0.0 }) + if p.is_empty() { 0.65 } else { (i as f64 + 0.5) / count as f64 * 0.7 - 0.35 };
            json!({ "id": id, "locked": !interactive, "handleKind": if incoming { "input" } else { "output" }, "angle": angle, "radius": 3.0 })
        };
        let mut handles: Vec<Value> = node.inputs.iter().enumerate().map(|(i, port)| handle(port, true, i)).chain(node.outputs.iter().enumerate().map(|(i, port)| handle(port, false, i))).collect();
        handles.push(json!({ "id": board_wildcard_handle_id(&node.id, true), "locked": !interactive, "handleKind": "input", "angle": std::f64::consts::PI + 0.65, "radius": 3.0 }));
        handles.push(json!({ "id": board_wildcard_handle_id(&node.id, false), "locked": !interactive, "handleKind": "output", "angle": 0.65, "radius": 3.0 }));
        let mut ids = std::collections::HashSet::new();
        handles.retain(|handle| handle.get("id").and_then(Value::as_str).is_some_and(|id| ids.insert(id.to_owned())));
        json!({ "id": node.id, "locked": !interactive, "nodeKind": kind, "shape": "rectangle", "x": node.x, "y": node.y, "width": node.width, "height": node.height, "text": text, "handles": handles })
    }).collect();
    let endpoint = |node: &str, port: &str, incoming: bool| directional_handle_id(node, port, incoming, split.contains(&(node, port)));
    let edges: Vec<Value> = view.edges.iter().map(|edge| {
        let (tone, label) = decoration(&edge.id, edge.label.as_deref().unwrap_or(&edge.id));
        let kind = format!("{tone}-{}", if view.directed_edges.contains(&edge.id) { "directed" } else { "undirected" });
        json!({ "id": edge.id, "locked": !interactive, "edgeKind": kind, "source": if edge.source_port_id.is_empty() { board_wildcard_handle_id(&edge.source_node_id, false) } else { endpoint(&edge.source_node_id, &edge.source_port_id, false) }, "target": if edge.target_port_id.is_empty() { board_wildcard_handle_id(&edge.target_node_id, true) } else { endpoint(&edge.target_node_id, &edge.target_port_id, true) }, "label": label })
    }).collect();
    let snapshot = json!({ "schema": "board.ports.directed.v1", "nodes": nodes, "edges": edges, "meta": { "kindCatalogs": { "nodes": [], "handles": [], "edges": [], "wires": [] }, "kindCompatibility": [] } });
    let mut scene = Board2dScene::base(snapshot.to_string(), camera_json, interactive);
    let colors = [("kept","#75818f"),("added","#16864a"),("removed","#bd3c3c"),("forbidden","#a35a12"),("focused","#4169c1"),("matched","#16818c"),("muted","#858585")];
    let node_kinds: Vec<Value> = colors.iter().map(|(id,color)| json!({ "id": id, "shape": "rectangle", "color": color })).collect();
    let edge_kinds: Vec<Value> = colors.iter().flat_map(|(id,color)| [json!({ "id": format!("{id}-directed"), "color": color, "directed": true, "targetTip": "arrow" }), json!({ "id": format!("{id}-undirected"), "color": color, "directed": false, "targetTip": "none" })]).collect();
    scene.glyph_catalogs_json = json!({ "nodeKinds": node_kinds, "edgeKinds": edge_kinds, "handleKinds": [{ "id": "input", "color": "#75818f" }, { "id": "output", "color": "#75818f" }], "wireKinds": [] }).to_string();
    scene.selectable_nodes = interactive; scene.selectable_edges = interactive; scene.selectable_handles = interactive;
    scene
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_plugin::{NodeGraphNodeRecord, NodeGraphPortRecord, NodeGraphEdgeRecord};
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
        let scene = board_scene(view, "{}".into(), true);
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
        for (id, source, source_port, target, target_port) in [("ba", "b", "out", "a", "shared"), ("ac", "a", "shared", "c", "in")] {
            view.edges.push(NodeGraphEdgeRecord { id: id.into(), source_node_id: source.into(), source_port_id: source_port.into(), target_node_id: target.into(), target_port_id: target_port.into(), label: None });
        }
        let scene = board_scene(view, "{}".into(), true);
        let snapshot: semio_os_infinite_board_schema::BoardSnapshot = semio_framework_pack_json::from_json_str(&scene.snapshot_json, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
        let ids: std::collections::BTreeSet<_> = snapshot.nodes.iter().flat_map(|node| node.handles.as_ref().unwrap().iter().map(|handle| handle.id.as_str())).collect();
        let actual: serde_json::Value = serde_json::from_str(&scene.snapshot_json).unwrap();
        for (index, edge) in expected["edges"].as_array().unwrap().iter().enumerate() {
            for key in ["id", "source", "target"] { assert_eq!(actual["edges"][index][key], edge[key]); }
            for key in ["source", "target"] { assert!(ids.contains(edge[key].as_str().unwrap())); }
        }
        let handles = actual["nodes"][0]["handles"].as_array().unwrap();
        for (id, kind) in [("s1:ashared", "input"), ("r1:ashared", "output")] {
            assert_eq!(handles.iter().filter(|handle| handle["id"] == id && handle["handleKind"] == kind).count(), 1);
        }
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
            view.edges.push(NodeGraphEdgeRecord { id: edge["id"].as_str().unwrap().into(), source_node_id: source.split_once('@').unwrap().0.into(), source_port_id: "out".into(), target_node_id: target.split_once('@').unwrap().0.into(), target_port_id: "in".into(), label: None });
        }
        view.directed_edges.insert("ab".into());
        let scene = board_scene(view, r#"{"x":0,"y":0,"zoom":1}"#.into(), false);
        let decoded: semio_os_infinite_board_schema::BoardSnapshot = semio_framework_pack_json::from_json_str(&scene.snapshot_json, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("board decoder accepts projected graph");
        assert_eq!(decoded.nodes.len(), 3);
        assert_eq!(decoded.edges.len(), 3);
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
}
