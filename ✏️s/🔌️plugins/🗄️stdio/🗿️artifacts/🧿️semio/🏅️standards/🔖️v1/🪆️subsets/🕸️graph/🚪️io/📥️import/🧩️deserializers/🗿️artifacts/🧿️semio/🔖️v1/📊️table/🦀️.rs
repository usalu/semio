//! 📊️ `s.stdio.semio/v1/table` → `graph`. A table with `element` and `id` columns is read back field for field; one with
//! `source` and `target` columns is an edge list; any other table becomes one unconnected node per row.

use semio_framework_diagnostic::notice::{Notice, Noticed};
use semio_s_artifact_stdio_semio_graph_snapshot::schema::snapshot::{GraphEdgeId, GraphNodeId, SemioGraphEdge, SemioGraphNode, SemioGraphPort, SemioGraphPortKind, SemioGraphSnapshot, STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_table_model::schema::snapshot::{SemioTableRow, SemioTableSnapshot};
use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry};

fn shown(value: &SemioValue) -> String {
    match value {
        SemioValue::Str { value } => value.clone(),
        SemioValue::Int { lexeme } | SemioValue::Float { lexeme } => lexeme.clone(),
        SemioValue::Bool { value } => value.to_string(),
        _ => String::new(),
    }
}

struct Row<'a> {
    table: &'a SemioTableSnapshot,
    row: &'a SemioTableRow,
}

impl Row<'_> {
    fn cell(&self, name: &str) -> Option<&SemioValue> {
        self.table.columns.iter().position(|column| column.name == name).and_then(|at| self.row.cells.get(at)).filter(|value| **value != SemioValue::Null)
    }

    fn text(&self, name: &str) -> String {
        self.cell(name).map(shown).unwrap_or_default()
    }

    fn number(&self, name: &str) -> f64 {
        self.text(name).parse().unwrap_or(0.0)
    }

    fn map(&self, name: &str) -> Vec<SemioValueEntry> {
        match self.cell(name) {
            Some(SemioValue::Map { entries }) => entries.clone(),
            _ => Vec::new(),
        }
    }

    fn ports(&self) -> Vec<SemioGraphPort> {
        let Some(SemioValue::List { items }) = self.cell("ports") else { return Vec::new() };
        items.iter().filter_map(|item| {
            let SemioValue::Map { entries } = item else { return None };
            let find = |key: &str| entries.iter().find(|entry| entry.key == key).map(|entry| &entry.value);
            let kind = match find("kind").map(shown).as_deref() { Some("out") => SemioGraphPortKind::Out, Some("inOut") => SemioGraphPortKind::InOut, _ => SemioGraphPortKind::In };
            let properties = match find("properties") { Some(SemioValue::Map { entries }) => entries.clone(), _ => Vec::new() };
            Some(SemioGraphPort { name: find("name").map(shown).unwrap_or_default(), kind, category: find("category").map(shown).unwrap_or_default(), properties })
        }).collect()
    }
}

fn node(id: String) -> SemioGraphNode {
    SemioGraphNode { id: GraphNodeId { value: id }, kind: String::new(), label: String::new(), position: Default::default(), width: 0.0, height: 0.0, ports: Vec::new(), properties: Vec::new() }
}

/// 🕸️ The table as a graph.
pub fn table_to_graph(table: &SemioTableSnapshot) -> Noticed<SemioGraphSnapshot> {
    let has = |name: &str| table.columns.iter().any(|column| column.name == name);
    let rows = table.rows.iter().map(|row| Row { table, row });
    let (mut nodes, mut edges, mut notices) = (Vec::<SemioGraphNode>::new(), Vec::new(), Vec::new());
    let edge = |row: &Row<'_>, id: String| SemioGraphEdge {
        id: GraphEdgeId { value: id }, source: GraphNodeId { value: row.text("source") }, target: GraphNodeId { value: row.text("target") },
        kind: row.text("kind"), label: row.text("label"),
        source_port: row.cell("sourcePort").map(shown), target_port: row.cell("targetPort").map(shown), properties: row.map("properties"),
    };
    let extra = |row: &Row<'_>, used: &[&str]| -> Vec<SemioValueEntry> {
        table.columns.iter().zip(&row.row.cells).filter(|(column, value)| !used.contains(&column.name.as_str()) && **value != SemioValue::Null)
            .map(|(column, value)| SemioValueEntry { key: column.name.clone(), value: value.clone() }).collect()
    };
    if has("element") && has("id") {
        let mut skipped = 0usize;
        for row in rows {
            match row.text("element").as_str() {
                "node" => nodes.push(SemioGraphNode {
                    id: GraphNodeId { value: row.text("id") }, kind: row.text("kind"), label: row.text("label"),
                    position: semio_s_artifact_stdio_semio_base::schema::geometry::SemioPoint2 { x: row.number("x"), y: row.number("y") },
                    width: row.number("width"), height: row.number("height"), ports: row.ports(), properties: row.map("properties"),
                }),
                "edge" => edges.push(edge(&row, row.text("id"))),
                _ => skipped += 1,
            }
        }
        if skipped > 0 {
            notices.push(Notice::new("convert.rowsSkipped", &[("count", skipped.to_string())], "rows that are neither node nor edge are left out", "Zeilen, die weder Knoten noch Kante sind, werden weggelassen"));
        }
    } else if has("source") && has("target") {
        for (index, row) in rows.enumerate() {
            let mut link = edge(&row, format!("edge-{}", index + 1));
            link.properties = extra(&row, &["source", "target", "kind", "label"]);
            for end in [&link.source.value, &link.target.value] {
                if !nodes.iter().any(|node| node.id.value == *end) {
                    nodes.push(node(end.clone()));
                }
            }
            edges.push(link);
        }
        notices.push(Notice::new("convert.nodesInferred", &[], "nodes are only the named ends of the edges", "Knoten sind nur die genannten Enden der Kanten"));
    } else {
        for (index, row) in rows.enumerate() {
            let mut one = node(format!("row-{}", index + 1));
            one.properties = extra(&row, &[]);
            nodes.push(one);
        }
        notices.push(Notice::new("convert.noLinks", &[], "the table names no links, each row becomes one node", "die Tabelle nennt keine Verbindungen, jede Zeile wird ein Knoten"));
    }
    Noticed { value: SemioGraphSnapshot { schema: STDIO_SEMIOGRAPH_DOCUMENT_SCHEMA.into(), nodes, edges }, notices }
}
