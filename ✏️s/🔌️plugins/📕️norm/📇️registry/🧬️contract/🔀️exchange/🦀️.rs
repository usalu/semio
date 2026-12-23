//! 🔀️ Norm importer/exporter mesh: the inputs of every norm as JSON, CSV, TSV and XLSX, its verification report as DOCX and PDF, and the typed mutations that turn an imported document into one edit.
//!
//! Everything works on the document's value tree typed by the norm's own snapshot JSON schema, so one implementation serves all norms. Formats compose the `🗄️stdio` artifacts.

extern crate semio_os_kernel as protocol;

/// 🚪️ One leaf per format and direction; every norm mounts them through its exchange commands.
#[path = "."]
pub mod io {
    #[path = "."]
    pub mod import {
        #[path = "🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📊️csv/🦀️.rs"]
        pub mod csv;
        #[path = "🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📑️tsv/🦀️.rs"]
        pub mod tsv;
        #[path = "🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📕️xlsx/🦀️.rs"]
        pub mod xlsx;
        #[path = "🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🧾️json/🦀️.rs"]
        pub mod json;
    }
    #[path = "."]
    pub mod export {
        #[path = "🚪️io/📤️export/🧵️serializers/🗿️artifacts/📊️csv/🦀️.rs"]
        pub mod csv;
        #[path = "🚪️io/📤️export/🧵️serializers/🗿️artifacts/📑️tsv/🦀️.rs"]
        pub mod tsv;
        #[path = "🚪️io/📤️export/🧵️serializers/🗿️artifacts/📕️xlsx/🦀️.rs"]
        pub mod xlsx;
        #[path = "🚪️io/📤️export/🧵️serializers/🗿️artifacts/🧾️json/🦀️.rs"]
        pub mod json;
        #[path = "🚪️io/📤️export/🧵️serializers/🗿️artifacts/📜️docx/🦀️.rs"]
        pub mod docx;
        #[path = "🚪️io/📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🦀️.rs"]
        pub mod pdf;
    }
}
#[path = "🧮️leaves/🦀️.rs"]
pub mod leaves;
#[path = "🗃️formats/🦀️.rs"]
pub mod formats;
#[path = "📑️report/🦀️.rs"]
pub mod report;
#[path = "🧭️import/🦀️.rs"]
pub mod import;

pub use formats::{read_inputs, write_inputs, InputFormat};
pub use import::{plan_import, Change, ImportPlan};
pub use leaves::Schema;
pub use report::{verification_report, write_report, Locale, Report, ReportFormat};

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

/// 📦️ One exported file: its name, its media type and its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExchangeFile {
    pub name: String,
    pub mime: &'static str,
    pub bytes: Vec<u8>,
}

/// 🚨️ Why a file could not be read or written; `place` names the sheet, row or path at fault.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExchangeError {
    pub place: String,
    pub reason: String,
}

impl ExchangeError {
    pub fn new(place: impl Into<String>, reason: impl Into<String>) -> Self {
        Self { place: place.into(), reason: reason.into() }
    }
}

impl std::fmt::Display for ExchangeError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.place.is_empty() {
            formatter.write_str(&self.reason)
        } else {
            write!(formatter, "{}: {}", self.place, self.reason)
        }
    }
}

impl std::error::Error for ExchangeError {}
