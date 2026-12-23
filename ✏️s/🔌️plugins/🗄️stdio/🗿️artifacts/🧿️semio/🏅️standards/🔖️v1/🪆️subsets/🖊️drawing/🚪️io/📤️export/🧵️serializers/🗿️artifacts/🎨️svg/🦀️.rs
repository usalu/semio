//! 🎨️ SVG 1.1 export for SEMIO drawings.

extern crate semio_os_kernel as store;

#[path = "🔖️1.1/✳️any/🦀️.rs"]
mod v1_1;

pub use v1_1::{svg_from_drawing, SemioDrawingToSvg, write_draw_path_segment};

pub use semio_framework_2d::text::DRAWING_TEXT_LINE_HEIGHT;

#[path = "🛤️path-command/🦀️.rs"]
mod path_command;

pub use path_command::SvgPathCommandText;

#[path = "🛤️path-command/📥️paged/🦀️.rs"]
mod paged_path;

pub use paged_path::SvgPagedPath;

#[path = "📄retained-document/🦀️.rs"]
mod retained_document;

pub use retained_document::{RetainedSvgInput, RetainedSvgStroke, RetainedSvgWriter};

use semio_plugin::ArtifactSerializer;
use semio_s_artifact_stdio_semio_drawing::schema::snapshot::SemioDrawingSnapshot;

/// 📄️ Serializes a SEMIO drawing through its canonical SVG 1.1 writer.
pub fn encode_svg(drawing: &SemioDrawingSnapshot) -> Result<Vec<u8>, String> {
    semio_framework_async::poll::resolve_ready(SemioDrawingToSvg::serialize(drawing))
        .map_err(|error| error.to_string())?
        .export_utf8()
}
