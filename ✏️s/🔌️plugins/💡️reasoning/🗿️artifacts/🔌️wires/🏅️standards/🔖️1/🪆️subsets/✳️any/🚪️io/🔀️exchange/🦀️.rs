//! 🔀️ Wires documents as neutral graphs and back: the board child is the graph, board handles are its ports, and the parent's
//! identity layer, kind catalogues and child handle travel as graph attributes.

use crate::{empty_wires_identity_snapshot, wires_content_handle, SemioGraphNode, SemioGraphSnapshot, SemioValue, SemioValueEntry, WiresContentChild, WiresSnapshot, STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA};
use semio_framework_value::{DslValue, FromValue, ToValue};
use semio_s_artifact_stdio_exchange_graph::{dsl_value_of, property, semio_value_of, GraphExchange, Notice, SemioGraphPort, SemioGraphPortKind, SemioPoint2};
use std::collections::{HashMap, HashSet};

/// 🪪️ The artifact kind a wires exchange carries.
pub const WIRES_EXCHANGE_KIND: &str = "s.reasoning.wires";
/// 🔌️ The category of a graph port that mirrors a board handle.
pub const WIRES_HANDLE_PORT_CATEGORY: &str = "wires.handle";

const IDENTITY_LAYER: &str = "identityLayer";
const META: &str = "meta";
const CHILD: &str = "child";
const CONTENT_SCHEMA: &str = "contentSchema";
const SOURCE_HANDLE: &str = "wires.sourceHandle";
const TARGET_HANDLE: &str = "wires.targetHandle";
const NATIVE_NODE_KEYS: &[&str] = crate::WIRES_NATIVE_NODE_KEYS;
const NATIVE_EDGE_KEYS: &[&str] = crate::WIRES_NATIVE_EDGE_KEYS;
const GRID_STEP: f64 = 120.0;

/// 🧳️ A whole wires document: the parent snapshot and the board content its child handle names.
#[derive(Clone, Debug, PartialEq)]
pub struct WiresDocument {
    pub snapshot: WiresSnapshot,
    pub content: SemioGraphSnapshot,
}

/// 🚫️ Why a graph is not a wires document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WiresExchangeError(pub String);

impl std::fmt::Display for WiresExchangeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for WiresExchangeError {}

fn handle_ids(node: &SemioGraphNode) -> Vec<String> {
    let Some(SemioValue::List { items }) = property(&node.properties, "handles") else { return Vec::new() };
    items
        .iter()
        .filter_map(|item| match item {
            SemioValue::Map { entries } => match property(entries, "id") {
                Some(SemioValue::Str { value }) => Some(value.clone()),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// 📤️ The document as one graph; handles become ports and an edge ending on a handle joins the owning node at that port.
pub fn to_exchange(document: &WiresDocument) -> GraphExchange {
    let mut graph = document.content.clone();
    let ids: HashSet<String> = graph.nodes.iter().map(|node| node.id.value.clone()).collect();
    let mut owners: HashMap<String, String> = HashMap::new();
    for node in &mut graph.nodes {
        let handles = handle_ids(node);
        for handle in &handles {
            owners.entry(handle.clone()).or_insert_with(|| node.id.value.clone());
        }
        if node.ports.is_empty() {
            node.ports = handles.into_iter().map(|name| SemioGraphPort { name, kind: SemioGraphPortKind::InOut, category: WIRES_HANDLE_PORT_CATEGORY.into(), properties: Vec::new() }).collect();
        }
    }
    for edge in &mut graph.edges {
        for (end, port, marker) in [(&mut edge.source, &mut edge.source_port, SOURCE_HANDLE), (&mut edge.target, &mut edge.target_port, TARGET_HANDLE)] {
            if ids.contains(&end.value) || port.is_some() {
                continue;
            }
            if let Some(owner) = owners.get(&end.value) {
                *port = Some(std::mem::replace(&mut end.value, owner.clone()));
                edge.properties.push(SemioValueEntry { key: marker.into(), value: SemioValue::Bool { value: true } });
            }
        }
    }
    let mut exchange = GraphExchange::new(WIRES_EXCHANGE_KIND, graph);
    exchange.set_attribute(IDENTITY_LAYER, semio_value_of(&document.snapshot.wires_snapshot));
    exchange.set_attribute(META, semio_value_of(&document.snapshot.meta));
    exchange.set_attribute(CHILD, semio_value_of(&document.snapshot.content.to_value()));
    exchange.set_attribute(CONTENT_SCHEMA, SemioValue::Str { value: document.content.schema.clone() });
    exchange
}

fn attribute(exchange: &GraphExchange, key: &str) -> Result<DslValue, WiresExchangeError> {
    exchange.attribute(key).map(dsl_value_of).ok_or_else(|| WiresExchangeError(format!("the wires graph lacks its {key:?} attribute")))
}

/// 📥️ The document a graph describes. A graph this editor wrote reads back exactly; any other graph becomes a fresh board
/// without identities, and what it cannot show is named by the notices.
pub fn from_exchange(exchange: &GraphExchange) -> Result<(WiresDocument, Vec<Notice>), WiresExchangeError> {
    exchange.validate().map_err(|error| WiresExchangeError(error.message))?;
    if exchange.graph.nodes.iter().any(|node| node.id.value.is_empty()) {
        return Err(WiresExchangeError("a node has an empty id".into()));
    }
    let mut content = exchange.graph.clone();
    if exchange.kind == WIRES_EXCHANGE_KIND {
        content.schema = attribute(exchange, CONTENT_SCHEMA)?.as_str().ok_or_else(|| WiresExchangeError("the content schema is not a string".into()))?.to_string();
        for node in &mut content.nodes {
            node.ports.retain(|port| port.category != WIRES_HANDLE_PORT_CATEGORY);
        }
        for edge in &mut content.edges {
            for (end, port, marker) in [(&mut edge.source, &mut edge.source_port, SOURCE_HANDLE), (&mut edge.target, &mut edge.target_port, TARGET_HANDLE)] {
                if let Some(index) = edge.properties.iter().position(|entry| entry.key == marker) {
                    edge.properties.remove(index);
                    if let Some(handle) = port.take() {
                        end.value = handle;
                    }
                }
            }
        }
        let handle = WiresContentChild::from_value(attribute(exchange, CHILD)?).map_err(|error| WiresExchangeError(error.to_string()))?;
        let snapshot = WiresSnapshot { wires_snapshot: attribute(exchange, IDENTITY_LAYER)?, content: handle, meta: attribute(exchange, META)? };
        return Ok((WiresDocument { snapshot, content }, Vec::new()));
    }
    content.schema = STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA.into();
    let mut notices = Vec::new();
    let mut note = |count: usize, code: &'static str, english: &str, german: &str| {
        if count > 0 {
            notices.push(Notice::new(code, format!("{count} {english}"), format!("{count} {german}")));
        }
    };
    note(exchange.attributes.len(), "wires.exchange.attributes-dropped", "graph attribute(s) are not part of a wires document and were dropped", "Graph-Attribut(e) gehören nicht zu einem Leitungsdokument und wurden verworfen");
    let mut collisions = 0;
    for node in &mut content.nodes {
        let before = node.properties.len();
        node.properties.retain(|entry| !NATIVE_NODE_KEYS.contains(&entry.key.as_str()));
        collisions += before - node.properties.len();
    }
    for edge in &mut content.edges {
        let before = edge.properties.len();
        edge.properties.retain(|entry| !NATIVE_EDGE_KEYS.contains(&entry.key.as_str()));
        collisions += before - edge.properties.len();
    }
    note(collisions, "wires.exchange.property-dropped", "property(ies) named like a board field were dropped", "Eigenschaft(en) mit dem Namen eines Brettfelds wurden verworfen");
    note(content.nodes.iter().map(|node| node.ports.len()).sum(), "wires.exchange.ports-hidden", "port(s) are kept but not shown on the board", "Anschlüsse bleiben erhalten, werden auf dem Brett aber nicht angezeigt");
    note(content.edges.iter().filter(|edge| !edge.label.is_empty()).count(), "wires.exchange.edge-label-hidden", "edge label(s) are kept but not shown on the board", "Kantenbeschriftung(en) bleiben erhalten, werden auf dem Brett aber nicht angezeigt");
    if content.nodes.len() > 1 && content.nodes.iter().all(|node| node.position.x == 0.0 && node.position.y == 0.0) {
        let columns = (1..).find(|columns| columns * columns >= content.nodes.len()).unwrap_or(1);
        for (index, node) in content.nodes.iter_mut().enumerate() {
            node.position = SemioPoint2 { x: (index % columns) as f64 * GRID_STEP, y: (index / columns) as f64 * GRID_STEP };
        }
        note(content.nodes.len(), "wires.exchange.positions-generated", "node(s) had no position and were placed on a grid", "Knoten ohne Position wurden in einem Raster angeordnet");
    }
    let snapshot = WiresSnapshot { wires_snapshot: empty_wires_identity_snapshot(), content: wires_content_handle(&content), meta: DslValue::Null };
    Ok((WiresDocument { snapshot, content }, notices))
}

//#region 🍃️Leaves
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📰️xml/🔖️1.0/✳️any/🦀️.rs"]
pub mod xml_export;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📊️csv/🔖️rfc4180/✳️any/🦀️.rs"]
pub mod csv_export;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📕️xlsx/🔖️ecma-376/✳️any/🦀️.rs"]
pub mod xlsx_export;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"]
pub mod svg_export;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.7/✳️any/🦀️.rs"]
pub mod pdf_export;
#[path = "../📤️export/🧵️serializers/🗿️artifacts/📷️png/🔖️1.2/✳️any/🦀️.rs"]
pub mod png_export;
#[path = "../📥️import/🧩️deserializers/🗿️artifacts/📰️xml/🔖️1.0/✳️any/🦀️.rs"]
pub mod xml_import;
//#endregion 🍃️Leaves

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
