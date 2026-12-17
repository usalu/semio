//! 🪞️ The GraphQL wire mapping: the objects a GraphQL query returns, read back into the schema rows every surface emits, and the listing rules the CLI and the MCP tools share.
//!
//! @see ../🧬️schema/🔣️.json

use super::model::{Blocker, Status};
use serde_json::{json, Value};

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
