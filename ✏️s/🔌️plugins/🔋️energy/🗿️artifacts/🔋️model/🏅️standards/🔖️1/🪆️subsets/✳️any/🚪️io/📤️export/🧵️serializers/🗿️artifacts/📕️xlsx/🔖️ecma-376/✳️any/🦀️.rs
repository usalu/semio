//! 📕️ energy results → xlsx — one worksheet per table through the stdio table exchange.

use crate::results_tables::results_tables;
use semio_s_artifact_stdio_exchange_table::{export_tables, ExchangeError, Exported, Table, TableFormat};
use semio_s_plugin_energy_engine_results::Results;

pub fn register() {}

/// 📤️ Every one of `tables` as a worksheet of one workbook.
pub fn serialize_tables(tables: &[Table]) -> Result<Exported, ExchangeError> {
    export_tables(tables, TableFormat::Xlsx)
}

/// 📤️ Every table of a finished run as one workbook.
pub fn serialize_results(results: &Results, names: &dyn Fn(u32) -> String) -> Result<Exported, ExchangeError> {
    serialize_tables(&results_tables(results, names))
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
