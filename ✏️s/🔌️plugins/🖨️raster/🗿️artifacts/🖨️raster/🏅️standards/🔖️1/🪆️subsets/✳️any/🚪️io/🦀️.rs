//! 🚪️ IO s.raster (1/✳️any) — the lean raster io core: png/image bridge, composite, asset minting, binary/text/sqlite snapshot io and scene projection. The stdio format bridges live in `🏭️format-bridges`.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;
use semio_s_artifact_raster_raster_model::{RasterAssetChild, RasterImageAsset, RasterOwnedMap, RASTER_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

/// 📥️ The stdio format kinds this artifact can genuinely BUILD a document from — the single source
/// of truth `artifact_kind()` re-exports, so the workflow wire negotiator
/// (`🧰️framework/🛍️products/💻️os/🖥️host/🔀️workflow/🦀️.rs`'s `negotiate_wire_format`) can never pick a hop that
/// has no real decoder. `stdio.pdf` is absent on purpose: `PdfSnapshot`'s only per-page state is
/// `{width, height, text}` (no image XObject model at all), so there is nothing to read pixels out
/// of — the leaf itself says so with a typed `Err`.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    &["stdio.bmp", "stdio.dwg", "stdio.gif", "stdio.jpg", "stdio.json", "stdio.png", "stdio.svg", "stdio.tiff"]
}
/// 📤️ The stdio format kinds this artifact can genuinely EMIT — same single-source-of-truth rule as
/// `import_stdio_kinds`. `stdio.dwg`/`stdio.pdf` are absent on purpose: both of stdio's own
/// `s.stdio.semio/v1/drawing` bridges into those formats drop `DrawNode::Image` outright (their own
/// module docs say so), so a raster composite would encode as an empty drawing/text-only page.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    &["stdio.bmp", "stdio.gif", "stdio.jpg", "stdio.json", "stdio.png", "stdio.svg", "stdio.tiff"]
}

#[path = "💾️binary/🦀️.rs"]
pub mod binary;

#[path = "📝️text/🦀️.rs"]
pub mod text;

#[path = "🪶️sqlite/🦀️.rs"]
pub mod sqlite;

#[path = "🪪️asset-and-kind/🦀️.rs"]
mod asset_and_kind;
pub use asset_and_kind::*;

pub use semio_s_artifact_raster_raster_io_media_bridge::*;
#[cfg(any(test, feature = "testkit"))]
pub use semio_s_artifact_raster_raster_io_media_bridge::testing;

#[path = "🎞️scene-projection/🦀️.rs"]
mod scene_projection;
pub use scene_projection::{document_sync_json, assets_json_from_document, raster_readonly_scene};

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
