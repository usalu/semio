//! 🧪️ Laws of the PDF cross-reference cursors that need only the published cursors.

#![cfg(test)]
#![allow(async_fn_in_trait)]


pub use semio_s_artifact_stdio_pdf_xref_stream::*;

#[path = "../../../../📦️object-stream/🧪️tests/🔬️unit/🦀️.rs"]
mod object_stream_laws;

#[path = "../../../../🧭️section/🧪️tests/🔬️unit/🦀️.rs"]
mod section_laws;

#[path = "../../../../../📑️classic/🧪️tests/🔬️unit/🦀️.rs"]
mod classic_laws;

#[path = "../../../../../📚️file-order/🧪️tests/🔬️unit/🦀️.rs"]
mod file_order_laws;

#[path = "../../../../../📦️normal-projection/🧪️tests/🔬️unit/🦀️.rs"]
mod normal_projection_laws;

#[path = "../../../../../📨️trailer-fold/🧪️tests/🔬️unit/🦀️.rs"]
mod trailer_fold_laws;

#[path = "../../../../../🔎️footer/🧪️tests/🔬️unit/🦀️.rs"]
mod footer_laws;

#[path = "../../../../../🗃️graph-materialization/🧪️tests/🔬️unit/🦀️.rs"]
mod graph_materialization_laws;

#[path = "../../../../../🛤️structured-file/🧪️tests/🔬️unit/🦀️.rs"]
mod structured_file_laws;
