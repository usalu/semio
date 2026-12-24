//! 📋️ The node table and the edge table of a graph, written through the shared table exchange.

use crate::{attributes_dropped, Exported, GraphError, GraphExchange, GraphFormat, Notice, SemioGraphPortKind, SemioValue, SemioValueEntry};
use semio_framework_pack_json::to_json_string;
use semio_s_artifact_stdio_exchange_table::{export_tables, Cell, Language, Table, TableFormat};

const NODE_COLUMNS: [&str; 8] = ["id", "kind", "label", "x", "y", "width", "height", "ports"];
const EDGE_COLUMNS: [&str; 7] = ["id", "source", "sourcePort", "target", "targetPort", "kind", "label"];

fn cell(value: &SemioValue) -> Cell {
    match value {
        SemioValue::Null => Cell::Empty,
        SemioValue::Bool { value } => Cell::Bool(*value),
        SemioValue::Int { lexeme } => lexeme.parse::<i64>().map_or_else(|_| Cell::Text(lexeme.clone()), Cell::Integer),
        SemioValue::Float { lexeme } => lexeme.parse::<f64>().map_or_else(|_| Cell::Text(lexeme.clone()), Cell::Number),
        SemioValue::Str { value } => Cell::Text(value.clone()),
        other => Cell::Text(to_json_string(other)),
    }
}

fn table(name: &str, fixed: &[&str], rows: Vec<(Vec<Cell>, &[SemioValueEntry])>) -> Table {
    let mut keys: Vec<&str> = Vec::new();
    for (_, properties) in &rows {
        for entry in *properties {
            if !keys.contains(&entry.key.as_str()) {
                keys.push(&entry.key);
            }
        }
    }
    let columns = fixed.iter().map(|column| column.to_string()).chain(keys.iter().map(|key| if fixed.contains(key) { format!("property.{key}") } else { key.to_string() }));
    let mut table = Table::new(name, columns);
    for (mut row, properties) in rows {
        row.extend(keys.iter().map(|key| properties.iter().find(|entry| entry.key == *key).map_or(Cell::Empty, |entry| cell(&entry.value))));
        table.push(row);
    }
    table
}

/// 🔵️ One row per node.
pub fn node_table(exchange: &GraphExchange) -> Table {
    let rows = exchange.graph.nodes.iter().map(|node| {
        let ports: Vec<String> = node.ports.iter().map(|port| {
            let direction = match port.kind {
                SemioGraphPortKind::In => "in",
                SemioGraphPortKind::Out => "out",
                SemioGraphPortKind::InOut => "inout",
            };
            format!("{} ({direction})", port.name)
        }).collect();
        let row = vec![Cell::Text(node.id.value.clone()), Cell::Text(node.kind.clone()), Cell::Text(node.label.clone()), Cell::Number(node.position.x), Cell::Number(node.position.y), Cell::Number(node.width), Cell::Number(node.height), Cell::Text(ports.join("; "))];
        (row, node.properties.as_slice())
    }).collect();
    table("nodes", &NODE_COLUMNS, rows)
}

/// ➡️ One row per edge.
pub fn edge_table(exchange: &GraphExchange) -> Table {
    let rows = exchange.graph.edges.iter().map(|edge| {
        let row = vec![Cell::Text(edge.id.value.clone()), Cell::Text(edge.source.value.clone()), Cell::Text(edge.source_port.clone().unwrap_or_default()), Cell::Text(edge.target.value.clone()), Cell::Text(edge.target_port.clone().unwrap_or_default()), Cell::Text(edge.kind.clone()), Cell::Text(edge.label.clone())];
        (row, edge.properties.as_slice())
    }).collect();
    table("edges", &EDGE_COLUMNS, rows)
}

pub(crate) fn export(exchange: &GraphExchange, format: GraphFormat) -> Result<Exported, GraphError> {
    let (tables, format) = match format {
        GraphFormat::NodesCsv => (vec![node_table(exchange)], TableFormat::Csv),
        GraphFormat::EdgesCsv => (vec![edge_table(exchange)], TableFormat::Csv),
        _ => (vec![node_table(exchange), edge_table(exchange)], TableFormat::Xlsx),
    };
    let written = export_tables(&tables, format).map_err(GraphError::new)?;
    let mut notices: Vec<Notice> = written.losses.iter().map(|loss| Notice::new(loss.code(), loss.message(Language::En), loss.message(Language::De))).collect();
    notices.extend(attributes_dropped(exchange));
    Ok(Exported { bytes: written.bytes, notices })
}
