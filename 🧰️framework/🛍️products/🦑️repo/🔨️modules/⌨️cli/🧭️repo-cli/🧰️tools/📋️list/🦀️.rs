//! 📋️ Emits native inventory rows in registry order.
use serde::{Serialize, Serializer};
use semio_framework_tool_registry::resolve::{Command, Resolution};
use serde_json::Value;
use std::io::{self, Write};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Row<'a> {
    adapter: &'a Value,
    allowed_callers: &'a Value,
    capabilities: &'a Value,
    command: Option<String>,
    id: &'a Value,
    kind: &'a Value,
    pin: Value,
    prefix: Vec<String>,
    source: String,
    suffix: Vec<String>,
    summary: &'a Value,
    tried: Vec<String>,
}

pub(super) fn row(entry: &Value, resolution: Resolution, tried: Vec<String>) -> Row<'_> {
    let (command, prefix, suffix) = match resolution.command {
        Some(Command { path, prefix, suffix }) => (Some(path), prefix, suffix),
        None => (None, Vec::new(), Vec::new()),
    };
    Row {
        adapter: &entry["adapter"], allowed_callers: &entry["allowedCallers"], capabilities: &entry["capabilities"],
        command, id: &entry["id"], kind: &entry["kind"], pin: resolution.pin, prefix, source: resolution.source,
        suffix, summary: &entry["summary"], tried,
    }
}

pub(super) fn json_rows<T: Serialize>(output: &mut impl Write, rows: impl Iterator<Item = T>) -> io::Result<()> {
    serde_json::Serializer::pretty(&mut *output).collect_seq(rows)?;
    writeln!(output)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
