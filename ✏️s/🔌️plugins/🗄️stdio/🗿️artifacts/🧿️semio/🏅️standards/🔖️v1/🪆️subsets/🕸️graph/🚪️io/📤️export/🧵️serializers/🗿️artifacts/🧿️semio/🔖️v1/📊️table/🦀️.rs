//! 📊️ `s.stdio.semio/v1/graph` → `table`: one row per node, then one per edge, with every graph field in its own column.

use semio_framework_diagnostic::notice::Noticed;
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::{SemioGraphPortKind, SemioGraphSnapshot};
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::{SemioTableCellKind, SemioTableColumn, SemioTableRow, SemioTableSnapshot, STDIO_SEMIOTABLE_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry};

/// 🏛️ The columns of a graph table, in order.
pub const COLUMNS: [(&str, SemioTableCellKind); 14] = [
    ("element", SemioTableCellKind::Str), ("id", SemioTableCellKind::Str), ("kind", SemioTableCellKind::Str), ("label", SemioTableCellKind::Str),
    ("source", SemioTableCellKind::Str), ("target", SemioTableCellKind::Str), ("sourcePort", SemioTableCellKind::Str), ("targetPort", SemioTableCellKind::Str),
    ("x", SemioTableCellKind::Float), ("y", SemioTableCellKind::Float), ("width", SemioTableCellKind::Float), ("height", SemioTableCellKind::Float),
    ("ports", SemioTableCellKind::Str), ("properties", SemioTableCellKind::Str),
];

fn string(value: &str) -> SemioValue {
    SemioValue::Str { value: value.into() }
}

fn float(value: f64) -> SemioValue {
    SemioValue::Float { lexeme: format!("{value:?}") }
}

fn entry(key: &str, value: SemioValue) -> SemioValueEntry {
    SemioValueEntry { key: key.into(), value }
}

/// 🧾️ The graph as a table.
pub fn graph_to_table(graph: &SemioGraphSnapshot) -> Noticed<SemioTableSnapshot> {
    let mut rows = Vec::with_capacity(graph.nodes.len() + graph.edges.len());
    for node in &graph.nodes {
        let ports = node.ports.iter().map(|port| {
            let kind = match port.kind { SemioGraphPortKind::In => "in", SemioGraphPortKind::Out => "out", SemioGraphPortKind::InOut => "inOut" };
            SemioValue::Map { entries: vec![entry("name", string(&port.name)), entry("kind", string(kind)), entry("category", string(&port.category)), entry("properties", SemioValue::Map { entries: port.properties.clone() })] }
        }).collect();
        rows.push(SemioTableRow { cells: vec![
            string("node"), string(&node.id.value), string(&node.kind), string(&node.label), SemioValue::Null, SemioValue::Null, SemioValue::Null, SemioValue::Null,
            float(node.position.x), float(node.position.y), float(node.width), float(node.height), SemioValue::List { items: ports }, SemioValue::Map { entries: node.properties.clone() },
        ] });
    }
    for edge in &graph.edges {
        rows.push(SemioTableRow { cells: vec![
            string("edge"), string(&edge.id.value), string(&edge.kind), string(&edge.label), string(&edge.source.value), string(&edge.target.value),
            edge.source_port.as_deref().map_or(SemioValue::Null, string), edge.target_port.as_deref().map_or(SemioValue::Null, string),
            SemioValue::Null, SemioValue::Null, SemioValue::Null, SemioValue::Null, SemioValue::Null, SemioValue::Map { entries: edge.properties.clone() },
        ] });
    }
    let columns = COLUMNS.iter().map(|(name, kind)| SemioTableColumn { name: (*name).into(), kind: *kind }).collect();
    Noticed::plain(SemioTableSnapshot { schema: STDIO_SEMIOTABLE_DOCUMENT_SCHEMA.into(), columns, rows })
}
