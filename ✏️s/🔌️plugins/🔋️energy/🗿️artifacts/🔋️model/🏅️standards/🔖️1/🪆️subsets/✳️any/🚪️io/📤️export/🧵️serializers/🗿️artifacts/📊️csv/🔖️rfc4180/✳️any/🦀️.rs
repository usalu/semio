//! 📊️ energy results → csv — one RFC 4180 table through the stdio table exchange; csv holds one table, so further tables are reported as losses.

use crate::results_tables::results_tables;
use semio_s_artifact_stdio_exchange_table::{export_tables, ExchangeError, Exported, Table, TableFormat};
use semio_s_plugin_energy_engine_results::Results;

pub fn register() {}

/// 📤️ The first of `tables` as csv, naming every table left out.
pub fn serialize_tables(tables: &[Table]) -> Result<Exported, ExchangeError> {
    export_tables(tables, TableFormat::Csv)
}

/// 📤️ The per-surface table of a finished run as csv.
pub fn serialize_results(results: &Results, names: &dyn Fn(u32) -> String) -> Result<Exported, ExchangeError> {
    serialize_tables(&results_tables(results, names))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
