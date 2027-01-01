//! 🕸️ Puzzle 2D nodes as port graph nodes, handles as undirected ports and edges between their owners.
use std::collections::BTreeMap;

use semio_s_artifact_puzzle_2d_mutations::Puzzle2dSnapshot;
use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::records::{Puzzle2dEdge, Puzzle2dNode, Puzzle2dNodeAnchor};
use semio_s_trinity_port_graph_rewriting::{Edge, Endpoint, Node, Port, PortDirection, PortGraph, Properties, Value};

use crate::refusal::{Puzzle2dElement, Puzzle2dRefusal};
use crate::PUZZLE2D_REWRITE_MAXIMUM_ITEMS;

pub(crate) const DEFAULT_RADIUS: f64 = 24.0;
pub(crate) const DEFAULT_EXTENT: f64 = 48.0;

/// 🗺️ The port graph of a document and the handle id behind every (node, port) pair.
pub struct Puzzle2dProjection {
    pub graph: PortGraph,
    pub handles: BTreeMap<(String, String), String>,
}

/// ✂️ The port id of a handle: the handle id without its node's `node:` prefix, so one rule names the same port on every node.
pub(crate) fn port_id<'a>(node: &str, handle: &'a str) -> &'a str {
    handle.strip_prefix(node).and_then(|rest| rest.strip_prefix(':')).filter(|rest| !rest.is_empty()).unwrap_or(handle)
}

pub(crate) fn is_rectangle(node: &Puzzle2dNode) -> bool {
    node.shape.as_ref().is_some_and(|shape| shape.eq_str("rectangle"))
}

pub(crate) fn extent(node: &Puzzle2dNode) -> (f64, f64) {
    if is_rectangle(node) {
        (node.width.unwrap_or(DEFAULT_EXTENT), node.height.unwrap_or(DEFAULT_EXTENT))
    } else {
        let diameter = 2.0 * node.radius.unwrap_or(DEFAULT_RADIUS);
        (diameter, diameter)
    }
}

fn node_properties(node: &Puzzle2dNode) -> Properties {
    let mut properties = Properties::new();
    let mut put = |key: &str, value: Option<Value>| {
        if let Some(value) = value {
            properties.insert(key.into(), value);
        }
    };
    put("shape", node.shape.as_ref().map(|shape| Value::String(shape.to_string_owner())));
    put("radius", node.radius.map(Value::Number));
    put("iconKind", node.icon_kind.as_ref().map(|icon| Value::String(icon.to_string_owner())));
    put("root", node.root.map(Value::Bool));
    put("scale", node.scale.map(Value::Number));
    put("visible", node.visible.map(Value::Bool));
    put("locked", node.locked.map(Value::Bool));
    put("anchor", Some(Value::String(match node.anchor { Puzzle2dNodeAnchor::Fixed => "fixed", Puzzle2dNodeAnchor::Derived => "derived" }.into())));
    properties
}

pub(crate) fn edge_properties(edge: &Puzzle2dEdge) -> Properties {
    let mut properties: Properties = [("gap", edge.gap), ("shift", edge.shift), ("rise", edge.rise), ("rotation", edge.rotation), ("turn", edge.turn), ("tilt", edge.tilt), ("x", edge.x), ("y", edge.y)]
        .into_iter()
        .map(|(key, value)| (key.into(), Value::Number(value)))
        .collect();
    for (key, value) in [("sourceTip", &edge.source_tip), ("targetTip", &edge.target_tip)] {
        if let Some(value) = value {
            properties.insert(key.into(), Value::String(value.to_string_owner()));
        }
    }
    for (key, value) in [("visible", edge.visible), ("locked", edge.locked)] {
        if let Some(value) = value {
            properties.insert(key.into(), Value::Bool(value));
        }
    }
    properties
}

/// 🧭️ Resolves every bare handle id to its one owning node and projects the document.
///
/// # Errors
/// Refuses duplicate ids, ambiguous handle ids, dangling edges, non-finite numbers and oversized boards.
pub fn project_puzzle2d(snapshot: &Puzzle2dSnapshot) -> Result<Puzzle2dProjection, Puzzle2dRefusal> {
    let total = snapshot.nodes.iter().try_fold(snapshot.edges.len(), |total, node| {
        let total = total + 1 + node.handles.len();
        (total <= PUZZLE2D_REWRITE_MAXIMUM_ITEMS).then_some(total)
    });
    if total.is_none_or(|total| total > PUZZLE2D_REWRITE_MAXIMUM_ITEMS) {
        return Err(Puzzle2dRefusal::ItemLimit);
    }
    let mut handles = BTreeMap::new();
    let mut owners: BTreeMap<String, (String, String)> = BTreeMap::new();
    let mut nodes = Vec::with_capacity(snapshot.nodes.len());
    let mut node_ids = std::collections::BTreeSet::new();
    for node in &snapshot.nodes {
        let id = node.id.to_string_owner();
        if !node_ids.insert(id.clone()) {
            return Err(Puzzle2dRefusal::DuplicateId { element: Puzzle2dElement::Node, id });
        }
        let mut ports = Vec::with_capacity(node.handles.len());
        for handle in &node.handles {
            let handle_id = handle.id.to_string_owner();
            let port = port_id(&id, &handle_id).to_string();
            if owners.insert(handle_id.clone(), (id.clone(), port.clone())).is_some() || handles.insert((id.clone(), port.clone()), handle_id.clone()).is_some() {
                return Err(Puzzle2dRefusal::AmbiguousHandle { handle: handle_id });
            }
            ports.push(Port { id: port, kind: handle.handle_kind.as_ref().map(|kind| kind.to_string_owner()).unwrap_or_default(), direction: PortDirection::Undirected, properties: Properties::new() });
        }
        let (width, height) = extent(node);
        nodes.push(Node {
            kind: node.node_kind.as_ref().map(|kind| kind.to_string_owner()).unwrap_or_default(),
            name: node.text.as_ref().map(|text| text.to_string_owner()).unwrap_or_default(),
            x: node.x,
            y: node.y,
            width,
            height,
            ports,
            properties: node_properties(node),
            id,
        });
    }
    let mut edges = Vec::with_capacity(snapshot.edges.len());
    for edge in &snapshot.edges {
        let id = edge.id.to_string_owner();
        let endpoint = |handle: String| match owners.get(&handle) {
            Some((node, port)) => Ok(Endpoint { node: node.clone(), port: Some(port.clone()) }),
            None => Err(Puzzle2dRefusal::UnknownHandle { edge: id.clone(), handle }),
        };
        edges.push(Edge {
            kind: edge.edge_kind.as_ref().map(|kind| kind.to_string_owner()).unwrap_or_default(),
            source: endpoint(edge.source.to_string_owner())?,
            target: endpoint(edge.target.to_string_owner())?,
            properties: edge_properties(edge),
            id,
            ..Edge::default()
        });
    }
    let graph = PortGraph::from_parts(nodes, edges).map_err(Puzzle2dRefusal::rule)?;
    Ok(Puzzle2dProjection { graph, handles })
}
