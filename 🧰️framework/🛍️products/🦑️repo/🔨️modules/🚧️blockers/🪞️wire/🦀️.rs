//! 🪞️ The GraphQL wire mapping: the objects a GraphQL query returns, read back into the schema rows every surface emits, and the listing rules the CLI and the MCP tools share.
//!
//! @see ../🧬️schema/🔣️.json

use super::model::{Blocker, Status};
use super::replay::SCHEMA;
use serde_json::{json, Value};
use std::sync::OnceLock;

const MEMBERS: [&str; 7] = ["status", "category", "severity", "decision", "priority", "kind", "scope"];
const DEFAULT_STATUSES: [Status; 3] = [Status::Open, Status::Accepted, Status::Deferred];

fn spelled(value: &Value) -> Value {
    match value {
        Value::Object(members) => Value::Object(members.iter().filter(|(_, member)| !member.is_null()).map(|(key, member)| (key.clone(), if MEMBERS.contains(&key.as_str()) { member.as_str().map_or_else(|| member.clone(), |text| Value::String(text.to_lowercase())) } else { spelled(member) })).collect()),
        Value::Array(items) => Value::Array(items.iter().map(spelled).collect()),
        other => other.clone(),
    }
}

impl Blocker {
    /// 🔁️ The row of a GraphQL `Blocker` object: enum members back in their wire spelling and no null, so serializing it yields exactly the schema's `Blocker`.
    pub fn from_graphql(value: &Value) -> Result<Self, String> {
        serde_json::from_value(spelled(value)).map_err(|error| error.to_string())
    }
}

/// 📚️ The rows of a list of GraphQL `Blocker` objects.
pub fn rows(values: &[Value]) -> Result<Vec<Blocker>, String> {
    values.iter().map(Blocker::from_graphql).collect()
}

/// 🎚️ The rows a coordinator reads by default, the unresolved ones awaiting or holding a decision (open, accepted, deferred), or every row when `everything`; at most `limit` of them, `0` meaning unlimited.
pub fn listed(rows: Vec<Blocker>, everything: bool, limit: usize) -> Vec<Blocker> {
    let kept = rows.into_iter().filter(|row| everything || DEFAULT_STATUSES.contains(&row.status));
    kept.take(if limit == 0 { usize::MAX } else { limit }).collect()
}

/// 🧾️ The schema's `Listing`: the rows and the GraphQL `BlockerWarning` objects, which already have the shape of the schema's `Warning`.
pub fn listing(rows: &[Blocker], warnings: &[Value]) -> Value {
    json!({"blockers": rows, "warnings": warnings})
}

/// 🎯️ The outcome of a report as `{blocker, confirmedExisting, similar}` of schema rows, read from the GraphQL `BlockerReport` object.
pub fn report_outcome(value: &Value) -> Result<Value, String> {
    let similar = rows(value["similar"].as_array().map_or(&[][..], Vec::as_slice))?;
    Ok(json!({"blocker": Blocker::from_graphql(&value["blocker"])?, "confirmedExisting": value["confirmedExisting"].as_bool().unwrap_or(false), "similar": similar}))
}

fn table_texts() -> &'static Value {
    static PARSED: OnceLock<Value> = OnceLock::new();
    PARSED.get_or_init(|| serde_json::from_str::<Value>(SCHEMA).map(|schema| schema["$defs"]["Table"]["const"].clone()).unwrap_or_default())
}

fn clipped(value: &str, width: usize) -> String {
    let flat = value.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() <= width { flat } else { format!("{}…", flat.chars().take(width - 1).collect::<String>()) }
}

fn columns(cells: [&str; 10]) -> String {
    format!("{:>3}  {:<16} {:<9} {:<4} {:<9} {:<13} {:>5} {:>4} {:>7}  {}", cells[0], cells[1], cells[2], cells[3], cells[4], cells[5], cells[6], cells[7], cells[8], cells[9])
}

/// 📊️ The human table of ranked blockers in exactly one language: one header line naming every column, then one block per blocker with its suggestion below; `None` when the schema's `Table` has no text in `language`, so no other language is ever substituted.
/// @see ../🧬️schema/🔣️.json `Table`
pub fn table(rows: &[Blocker], language: &str) -> Option<Vec<String>> {
    let texts = table_texts();
    let header: Vec<&str> = texts["columns"][language].as_array()?.iter().filter_map(Value::as_str).collect();
    let empty = texts["empty"][language].as_str()?;
    if rows.is_empty() {
        return Some(vec![empty.to_owned()]);
    }
    let mut lines = vec![columns(<[&str; 10]>::try_from(header).ok()?)];
    for (index, row) in rows.iter().enumerate() {
        let priority = row.priority.map_or("", super::model::Priority::as_str);
        let seen = format!("{}x", row.confirmations + 1);
        let (origins, score) = (row.origins.len().to_string(), format!("{:.1}", row.score));
        lines.push(columns([&(index + 1).to_string(), &clipped(&row.id, 16), row.status.as_str(), priority, row.severity.as_str(), row.category.as_str(), &seen, &origins, &score, &clipped(&row.summary, 90)]));
        let linked = [row.triage_ticket.as_deref(), row.ticket.as_deref()].into_iter().flatten().find(|ticket| !ticket.is_empty()).map(|ticket| format!("  ({ticket})")).unwrap_or_default();
        lines.push(format!("{:>5}↳ [{}/{}] {}{}", "", row.suggestion.scope, row.suggestion.kind, clipped(&row.suggestion.summary, 100), linked));
    }
    Some(lines)
}
