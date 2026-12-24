//! 🔢️ Named typed tables as a semio value: one unnamed or default sheet is a List of Maps, several become a Map of Lists.

use semio_s_artifact_stdio_semio_value_model::schema::snapshot::{SemioValue, SemioValueEntry, SemioValueSnapshot, STDIO_SEMIOVALUE_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_exchange_table::{Cell, Table};

fn value(cell: &Cell) -> SemioValue {
    match cell {
        Cell::Empty => SemioValue::Null,
        Cell::Text(text) => SemioValue::Str { value: text.clone() },
        Cell::Integer(number) => SemioValue::Int { lexeme: number.to_string() },
        Cell::Number(number) => SemioValue::Float { lexeme: format!("{number:?}") },
        Cell::Bool(flag) => SemioValue::Bool { value: *flag },
        Cell::Date(date) => SemioValue::Str { value: date.iso() },
        Cell::Formula { cached: Some(cached), .. } => value(cached),
        Cell::Formula { expression, cached: None } => SemioValue::Str { value: format!("={expression}") },
    }
}

fn rows(table: &Table) -> SemioValue {
    let items = table.rows.iter().map(|row| SemioValue::Map { entries: table.columns.iter().zip(row).map(|(key, cell)| SemioValueEntry { key: key.clone(), value: value(cell) }).collect() }).collect();
    SemioValue::List { items }
}

/// 🧱️ The value document of decoded tables.
pub fn snapshot(tables: &[Table]) -> SemioValueSnapshot {
    let root = match tables {
        [only] if only.name.is_empty() || only.name == "Sheet1" => rows(only),
        _ => SemioValue::Map { entries: tables.iter().map(|table| SemioValueEntry { key: table.name.clone(), value: rows(table) }).collect() },
    };
    SemioValueSnapshot { schema: STDIO_SEMIOVALUE_DOCUMENT_SCHEMA.into(), root, nodes: Vec::new() }
}
