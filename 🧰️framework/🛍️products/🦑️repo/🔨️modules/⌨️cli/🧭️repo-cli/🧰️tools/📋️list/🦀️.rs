//! 📋️ Emits native inventory rows in registry order.
use serde::Serializer;
use serde_json::Value;
use std::io::{self, Write};

pub(super) fn json_rows(output: &mut impl Write, rows: impl Iterator<Item = Value>) -> io::Result<()> {
    serde_json::Serializer::pretty(&mut *output).collect_seq(rows)?;
    writeln!(output)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
