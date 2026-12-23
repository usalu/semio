//! 🧾️ Tables as `{"tables":[{"name","columns","rows"}]}`; a bare array of objects or arrays is also read.

use crate::{Cell, Date, ExchangeError, LossKind, Losses, Table};
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::io::text::snapshot::{parse_json_text, write_json_text};
use semio_s_artifact_stdio_json::standards::v_rfc8259::subsets::base::schema::snapshot::{JsonMember, JsonValue};

fn string(value: &str) -> JsonValue {
    JsonValue::String { value: value.to_string() }
}

fn member(key: &str, value: JsonValue) -> JsonMember {
    JsonMember { key: key.to_string(), value }
}

fn cell_value(cell: &Cell, place: &str, losses: &mut Losses) -> JsonValue {
    match cell {
        Cell::Empty => JsonValue::Null,
        Cell::Text(text) => string(text),
        Cell::Integer(value) => JsonValue::Number { lexeme: value.to_string() },
        Cell::Number(value) if value.is_finite() => JsonValue::Number { lexeme: format!("{value:?}") },
        Cell::Number(value) => {
            losses.add(LossKind::NumberWrittenAsText, place);
            string(&value.to_string())
        }
        Cell::Bool(value) => JsonValue::Bool { value: *value },
        Cell::Date(date) => JsonValue::Object { members: vec![member("date", string(&date.iso()))] },
        Cell::Formula { expression, cached } => {
            let mut members = vec![member("formula", string(expression))];
            if let Some(cached) = cached {
                members.push(member("value", cell_value(cached, place, losses)));
            }
            JsonValue::Object { members }
        }
    }
}

pub(crate) fn write(tables: &[Table], losses: &mut Losses) -> Vec<u8> {
    let tables = tables.iter().map(|table| {
        let rows = table.rows.iter().map(|row| JsonValue::Array { items: row.iter().map(|cell| cell_value(cell, &table.name, losses)).collect() }).collect();
        JsonValue::Object {
            members: vec![member("name", string(&table.name)), member("columns", JsonValue::Array { items: table.columns.iter().map(|column| string(column)).collect() }), member("rows", JsonValue::Array { items: rows })],
        }
    }).collect();
    write_json_text(&JsonValue::Object { members: vec![member("tables", JsonValue::Array { items: tables })] }).into_bytes()
}

fn get<'a>(members: &'a [JsonMember], key: &str) -> Option<&'a JsonValue> {
    members.iter().find(|member| member.key == key).map(|member| &member.value)
}

fn read_cell(value: &JsonValue) -> Cell {
    match value {
        JsonValue::Null => Cell::Empty,
        JsonValue::Bool { value } => Cell::Bool(*value),
        JsonValue::Number { lexeme } => match lexeme.parse::<i64>() {
            Ok(value) => Cell::Integer(value),
            Err(_) => lexeme.parse::<f64>().ok().filter(|value| value.is_finite() && !lexeme.bytes().all(|byte| byte.is_ascii_digit() || byte == b'-')).map_or_else(|| Cell::Text(lexeme.clone()), Cell::Number),
        },
        JsonValue::String { value } => Cell::Text(value.clone()),
        JsonValue::Object { members } => {
            if let (1, Some(JsonValue::String { value })) = (members.len(), get(members, "date")) {
                if let Some(date) = Date::parse(value) {
                    return Cell::Date(date);
                }
            }
            if let Some(JsonValue::String { value }) = get(members, "formula") {
                if members.iter().all(|member| member.key == "formula" || member.key == "value") {
                    return Cell::Formula { expression: value.clone(), cached: get(members, "value").map(|cached| Box::new(read_cell(cached))) };
                }
            }
            Cell::Text(write_json_text(value))
        }
        JsonValue::Array { .. } => Cell::Text(write_json_text(value)),
    }
}

fn from_items(name: &str, items: &[JsonValue], losses: &mut Losses) -> Table {
    let mut table = Table { name: name.to_string(), ..Table::default() };
    if items.iter().all(|item| matches!(item, JsonValue::Object { .. })) {
        for item in items {
            let JsonValue::Object { members } = item else { continue };
            for member in members {
                if !table.columns.contains(&member.key) {
                    table.columns.push(member.key.clone());
                }
            }
        }
        for item in items {
            let JsonValue::Object { members } = item else { continue };
            table.rows.push(table.columns.iter().map(|column| get(members, column).map_or(Cell::Empty, read_cell)).collect());
        }
    } else {
        let mut records = items.iter().map(|item| match item {
            JsonValue::Array { items } => items.iter().map(read_cell).collect::<Vec<_>>(),
            other => vec![read_cell(other)],
        });
        table.columns = records.next().unwrap_or_default().iter().map(Cell::text).collect();
        table.rows = records.collect();
    }
    crate::align(&table, losses)
}

pub(crate) fn read(text: &str, losses: &mut Losses) -> Result<Vec<Table>, ExchangeError> {
    let value = parse_json_text(text).map_err(|error| ExchangeError::new(format!("not JSON: {error:?}")))?;
    match &value {
        JsonValue::Array { items } => Ok(vec![from_items("", items, losses)]),
        JsonValue::Object { members } => {
            let Some(JsonValue::Array { items }) = get(members, "tables") else { return Err(ExchangeError::new("expected a \"tables\" array or a top-level array")) };
            items.iter().map(|item| {
                let JsonValue::Object { members } = item else { return Err(ExchangeError::new("every table must be an object")) };
                let name = match get(members, "name") {
                    Some(JsonValue::String { value }) => value.clone(),
                    _ => String::new(),
                };
                let (Some(JsonValue::Array { items: columns }), Some(JsonValue::Array { items: rows })) = (get(members, "columns"), get(members, "rows")) else {
                    return Err(ExchangeError::new("every table needs \"columns\" and \"rows\" arrays"));
                };
                let table = Table {
                    name,
                    columns: columns.iter().map(|column| read_cell(column).text()).collect(),
                    rows: rows.iter().map(|row| match row {
                        JsonValue::Array { items } => items.iter().map(read_cell).collect(),
                        other => vec![read_cell(other)],
                    }).collect(),
                };
                Ok(crate::align(&table, losses))
            }).collect()
        }
        _ => Err(ExchangeError::new("expected tables as a JSON object or array")),
    }
}
