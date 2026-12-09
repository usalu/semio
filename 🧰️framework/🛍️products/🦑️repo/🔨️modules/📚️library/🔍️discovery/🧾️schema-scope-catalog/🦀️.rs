//! 🧾️ Native schema scope catalog: the inventory of every schema module (scope ids, exports, formats, hashes, findings), the byte-identical
//! catalog and index renderings and the `schema generate | check | docs | audit | verify | entries` subcommands built on them.
//! The TypeScript `🟦️.ts` beside this file is the oracle; `🧪️tests/🧫️fixtures` hold vectors recorded from it.
//! @see 🟦️.ts

#[path = "📖️ordered-json/🦀️.rs"]
pub mod json;
#[path = "📑️catalog-taxonomy/🦀️.rs"]
pub mod taxonomy;
#[path = "🌲️schema-walk/🦀️.rs"]
pub mod walk;
#[path = "🕵️corpus-detection/🦀️.rs"]
pub mod corpus;
#[path = "📄️schema-document/🦀️.rs"]
pub mod document;
#[path = "🌿️export-scan/🦀️.rs"]
pub mod export_scan;
#[path = "🧮️scope-inventory/🦀️.rs"]
pub mod inventory;
#[path = "🖌️catalog-render/🦀️.rs"]
pub mod render;
#[path = "🦀️registry-entries/🦀️.rs"]
pub mod registry;
#[path = "🧰️schema-commands/🦀️.rs"]
mod commands;

pub use commands::{run, run_with, shared_diagnostic_codes, verify_with_dump, ReportSink, Services, CargoRelayProducer, DirectoryReports};

use std::cell::RefCell;
use std::io::Write;

/// 🩺️ One machine-readable finding of the schema scope tooling; `code` is stable, `path` repository-relative.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub code: String,
    pub path: String,
    pub detail: String,
}

impl Diagnostic {
    /// 🆕️ A finding.
    pub fn new(code: impl Into<String>, path: impl Into<String>, detail: impl Into<String>) -> Self { Self { code: code.into(), path: path.into(), detail: detail.into() } }

    /// 🧾️ The `JSON.stringify` line of the finding.
    pub fn to_json_line(&self) -> String { format!("{{\"code\":{},\"path\":{},\"detail\":{}}}", json::quote(&self.code), json::quote(&self.path), json::quote(&self.detail)) }
}

/// 🛑️ Why a walk or a command ended early.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Stop {
    Cancelled,
    Failed(String),
}

impl From<String> for Stop {
    fn from(message: String) -> Self { Stop::Failed(message) }
}

/// 📣️ Progress and diagnostics on the error stream.
pub struct Log<'a> {
    sink: RefCell<&'a mut dyn Write>,
}

impl<'a> Log<'a> {
    /// 🆕️ Wraps the error stream.
    pub fn new(sink: &'a mut dyn Write) -> Self { Self { sink: RefCell::new(sink) } }

    /// 📈️ One `[schema] …` progress line.
    pub fn line(&self, text: &str) { let _ = writeln!(self.sink.borrow_mut(), "[schema] {text}"); }

    /// 📝️ One line exactly as given.
    pub fn raw(&self, text: &str) { let _ = writeln!(self.sink.borrow_mut(), "{text}"); }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
