//! 🧰️ Shared PDF 1.7 editor test harness: registered opens, shard hosts, shell sides, fixtures and reference-reader checks, compiled once for every `🔬️unit` law crate.

extern crate semio_os_kernel as store;

pub(crate) use semio_s_artifact_stdio_pdf_pdf_snapshot_value_tests::{editor, standards};

#[path = "../../🦀️.rs"]
mod harness;
pub use harness::*;
