//! 📊️ The block kind as `table` rows, `graph` nodes and links, and a `kit` of types.

use crate::{loss, refusal, BlockView, Class, Port, PortKind, Vocabulary};
use semio_framework::io_schema::{IoError, IoOutcome};
use semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2;
use semio_s_artifact_stdio_semio_graph::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode, SemioGraphPort, SemioGraphPortKind, SemioGraphSnapshot};
use semio_s_artifact_stdio_semio_kit::schema::snapshot::{SemioKitSnapshot, SemioKitType};
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::{SemioTableCellKind, SemioTableColumn, SemioTableRow, SemioTableSnapshot};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry};

fn text(value: &str) -> SemioValue {
    SemioValue::Str { value: value.to_string() }
}

fn number(value: f64) -> SemioValue {
    SemioValue::Float { lexeme: format!("{value:?}") }
}

/// 📏️ The named numbers of one port's placements.
fn placement(port: &Port) -> Vec<(&'static str, f64)> {
    let mut numbers = Vec::new();
    if let Some(planar) = port.planar {
        numbers.extend([("angle", planar.angle), ("distance", planar.distance)]);
    }
    if let Some(spatial) = port.spatial {
        let [x, y, z] = spatial.position;
        let [dx, dy, dz] = spatial.direction;
        numbers.extend([("x", x), ("y", y), ("z", z), ("directionX", dx), ("directionY", dy), ("directionZ", dz), ("radius", spatial.radius)]);
    }
    numbers
}

/// 📊️ One row per port, joined with its port kind; `planar` and `spatial` choose the placement columns.
pub fn table(view: &BlockView, planar: bool, spatial: bool) -> IoOutcome<SemioTableSnapshot> {
    let sample = Port { planar: planar.then(Default::default), spatial: spatial.then(Default::default), ..Port::default() };
    let columns = ["id", "kind", "kindName", "kindLabel", "kindColor", "linkKind", "label"]
        .into_iter()
        .map(|name| SemioTableColumn { name: name.into(), kind: SemioTableCellKind::Str })
        .chain(placement(&sample).into_iter().map(|(name, _)| SemioTableColumn { name: name.into(), kind: SemioTableCellKind::Float }))
        .collect();
    let rows = view
        .ports
        .iter()
        .map(|port| {
            let kind = view.port_kinds.iter().find(|kind| kind.id == port.kind);
            let of = |field: fn(&PortKind) -> &str| kind.map_or(SemioValue::Null, |kind| text(field(kind)));
            let mut cells = vec![text(&port.id), text(&port.kind), of(|kind| &kind.name), of(|kind| &kind.label), of(|kind| &kind.color), of(|kind| &kind.link_kind), port.label.as_deref().map_or(SemioValue::Null, text)];
            cells.extend(placement(port).into_iter().map(|(_, value)| number(value)));
            SemioTableRow { cells }
        })
        .collect();
    let mut diagnostics = view.dropped("a port table", &[Class::Identity, Class::Outline, Class::Compatibility, Class::Attributes, Class::Authors, Class::Representations]);
    diagnostics.push(loss("io.block.dropped", "a port table has no place for the kind's own identity"));
    if view.port_kinds.iter().any(|kind| view.ports.iter().all(|port| port.kind != kind.id)) {
        diagnostics.push(loss("io.block.dropped", "a port table has no row for a port kind no port uses"));
    }
    IoOutcome { value: SemioTableSnapshot { columns, rows, ..SemioTableSnapshot::default() }, diagnostics }
}

fn entry(key: &str, value: SemioValue) -> SemioValueEntry {
    SemioValueEntry { key: key.to_string(), value }
}

/// 🕸️ The kind as one node carrying its ports, its port kinds as further nodes and every compatibility rule as a link between them.
pub fn graph(view: &BlockView, words: Vocabulary) -> IoOutcome<SemioGraphSnapshot> {
    let kind_id = if view.identity.id.is_empty() { words.kind.to_string() } else { view.identity.id.clone() };
    let port_kind_node = |id: &str| format!("{}/{id}", words.port_kind);
    let ports = view
        .ports
        .iter()
        .map(|port| SemioGraphPort { name: port.id.clone(), kind: SemioGraphPortKind::InOut, category: port.kind.clone(), properties: port.label.iter().map(|label| entry("label", text(label))).chain(placement(port).into_iter().map(|(name, value)| entry(name, number(value)))).collect() })
        .collect();
    let width = view.outline.width.or(view.outline.radius.map(|radius| radius * 2.0)).unwrap_or_default();
    let height = view.outline.height.or(view.outline.radius.map(|radius| radius * 2.0)).unwrap_or_default();
    let mut nodes = vec![SemioGraphNode { id: GraphNodeId::new(kind_id), kind: words.kind.into(), label: view.identity.name.clone(), position: SemioPoint2::default(), width, height, ports, properties: vec![entry("label", text(&view.identity.label))] }];
    let mut referenced: Vec<&str> = view.port_kinds.iter().map(|kind| kind.id.as_str()).collect();
    for id in view.compatibility.iter().flat_map(|rule| [rule.source.as_str(), rule.target.as_str()]) {
        if !referenced.contains(&id) {
            referenced.push(id);
        }
    }
    nodes.extend(referenced.into_iter().map(|id| {
        let kind = view.port_kinds.iter().find(|kind| kind.id == id);
        let properties = kind.map_or_else(Vec::new, |kind| vec![entry("label", text(&kind.label)), entry("color", text(&kind.color)), entry("linkKind", text(&kind.link_kind))]);
        SemioGraphNode { id: GraphNodeId::new(port_kind_node(id)), kind: words.port_kind.into(), label: kind.map_or_else(|| id.to_string(), |kind| kind.name.clone()), position: SemioPoint2::default(), width: 0.0, height: 0.0, ports: Vec::new(), properties }
    }));
    let edges = view
        .compatibility
        .iter()
        .map(|rule| SemioGraphEdge { id: GraphEdgeId::new(rule.id.clone()), source: GraphNodeId::new(port_kind_node(&rule.source)), target: GraphNodeId::new(port_kind_node(&rule.target)), kind: "compatibility".into(), label: String::new(), source_port: None, target_port: None, properties: vec![entry("bidirectional", SemioValue::Bool { value: rule.bidirectional })] })
        .collect();
    let diagnostics = view.dropped("a graph", &[Class::Identity, Class::Attributes, Class::Authors, Class::Representations]);
    IoOutcome { value: SemioGraphSnapshot { nodes, edges, ..SemioGraphSnapshot::default() }, diagnostics }
}

/// 🧰️ The kind and each of its port kinds as one kit type apiece.
pub fn kit(view: &BlockView, words: Vocabulary) -> IoOutcome<SemioKitSnapshot> {
    let mut types = vec![SemioKitType { id: view.identity.id.clone(), name: view.identity.name.clone(), category: words.kind.into() }];
    types.extend(view.port_kinds.iter().map(|kind| SemioKitType { id: kind.id.clone(), name: kind.name.clone(), category: words.port_kind.into() }));
    let mut diagnostics = view.dropped("a kit type", &[Class::Identity, Class::Outline, Class::PortKindStyle, Class::Ports, Class::Compatibility, Class::Attributes, Class::Authors, Class::Representations]);
    if !view.identity.label.is_empty() && view.identity.label != view.identity.name {
        diagnostics.push(loss("io.block.dropped", "a kit type has no place for the kind label"));
    }
    IoOutcome { value: SemioKitSnapshot { types, ..SemioKitSnapshot::default() }, diagnostics }
}

/// 🧰️ Reads the one kind a kit holds: the type of this dimension's category, else the only type that is no port kind.
pub fn from_kit(kit: &SemioKitSnapshot, words: Vocabulary) -> Result<IoOutcome<BlockView>, IoError> {
    let marked: Vec<&SemioKitType> = kit.types.iter().filter(|kind| kind.category == words.kind).collect();
    let candidates = if marked.is_empty() { kit.types.iter().filter(|kind| kind.category != words.port_kind).collect() } else { marked };
    let [kind] = candidates.as_slice() else { return Err(refusal(format!("a block document defines exactly one {}; the kit offers {}", words.kind, candidates.len()))) };
    let mut view = BlockView::default();
    view.identity.id = kind.id.clone();
    view.identity.name = kind.name.clone();
    view.identity.label = kind.name.clone();
    view.port_kinds = kit.types.iter().filter(|other| other.category == words.port_kind).map(|other| PortKind { id: other.id.clone(), name: other.name.clone(), label: other.name.clone(), ..PortKind::default() }).collect();
    let mut diagnostics = vec![loss("io.block.missing", format!("a kit type names no {}s, compatibility rules or representations", words.port))];
    let unused = kit.types.len() - 1 - view.port_kinds.len();
    if unused > 0 {
        diagnostics.push(loss("io.block.dropped", format!("{unused} further kit types are not part of this block kind")));
    }
    if !kit.designs.is_empty() || !kit.objects.is_empty() || !kit.models.is_empty() || kit.properties.is_some() || !kit.representations.is_empty() {
        diagnostics.push(loss("io.block.dropped", "a block document has no place for kit designs, objects, models, properties or representation links"));
    }
    Ok(IoOutcome { value: view, diagnostics })
}
