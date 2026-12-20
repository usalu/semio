//! 🧵️ Controlled XML document writer.

pub mod schema { pub mod snapshot { pub use semio_s_artifact_stdio_xml_snapshot_document::snapshot::*; } }
#[cfg(test)]
pub use semio_s_artifact_stdio_xml_snapshot::standards;
#[path = "../../🧵️escape-cursor/🦀️.rs"]
mod escape_cursor;
#[path = "../../🦀️.rs"]
mod controlled_writer;
pub use controlled_writer::document::{XmlWriteCursor, XmlWriteTurn};
pub fn xml_wrap_attribute(column: usize, rendered_bytes: usize, closing_width: usize) -> bool {
    controlled_writer::layout::wrap_attribute(column, rendered_bytes, closing_width)
}
