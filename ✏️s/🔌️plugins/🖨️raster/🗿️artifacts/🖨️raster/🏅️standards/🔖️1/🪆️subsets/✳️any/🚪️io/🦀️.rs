//! 🚪️ IO s.raster (1/✳️any) — the lean raster io core: png/image bridge, composite, asset minting, binary/text/sqlite snapshot io and scene projection. The stdio format bridges live in `🏭️format-bridges`.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;
use semio_s_artifact_raster_raster_model::{RasterAssetChild, RasterImageAsset, RasterOwnedMap, RASTER_DOCUMENT_SCHEMA};
use semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot;

/// 📥️ [`RASTER_IMPORT_STDIO_KINDS`]. `stdio.svg` and `stdio.dwg` are absent: rasterizing vectors needs the native host renderer, which the plugin guest lacks.
pub fn import_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_raster_raster_model::snapshot::RASTER_IMPORT_STDIO_KINDS
}
/// 📤️ [`RASTER_EXPORT_STDIO_KINDS`]. `stdio.dwg` is absent: the drawing bridge drops raster images.
pub fn export_stdio_kinds() -> &'static [&'static str] {
    semio_s_artifact_raster_raster_model::snapshot::RASTER_EXPORT_STDIO_KINDS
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
pub use scene_projection::{document_sync_json, assets_json_from_document, publish_raster_scene, raster_readonly_scene, raster_readonly_spine};

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
