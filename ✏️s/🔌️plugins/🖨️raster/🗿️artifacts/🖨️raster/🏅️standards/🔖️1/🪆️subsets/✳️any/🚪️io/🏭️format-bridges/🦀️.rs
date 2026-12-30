//! 🏭️ Raster format transfer: the import and export bridges to every stdio format and the composer registry that offers them. The editor, the top crate and their tests never link this crate; the plugin composition adds it.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;
use semio_s_artifact_raster_raster_io::*;
use semio_s_artifact_raster_raster_model::{RasterImageAsset, RasterLayerNode, RasterTransform, RASTER_DOCUMENT_SCHEMA};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use {semio_os_kernel::io::io_dispatch,semio_framework_artifact_reference::Dialect,semio_os_kernel::io::ErasedComposeSource,semio_os_kernel::io::IoDirection,semio_os_kernel::io::IoPayload,semio_framework_artifact_reference::StandardId,semio_framework_artifact_reference::SubsetId};
use semio_s_artifact_stdio_semio_image::schema::snapshot::{SemioColorspace, SemioImageFrame, SemioImageSnapshot, STDIO_SEMIOIMAGE_DOCUMENT_SCHEMA};

#[path = "🏛️vector-and-gif-bridge/🦀️.rs"]
mod vector_and_gif_bridge;
pub use vector_and_gif_bridge::*;

#[path = "🧾️losses/🦀️.rs"]
mod losses;
pub use losses::*;

#[path = "🥞️psd/🦀️.rs"]
mod psd_bridge;
pub use psd_bridge::*;

#[path = "🧩️append/🦀️.rs"]
mod append;
pub use append::*;

#[path = "../🏗️derived-construction-and-analysis/🦀️.rs"]
mod derived_construction_and_analysis;
pub use derived_construction_and_analysis::*;

#[path = "../🎹️derived-composition-and-registry/🦀️.rs"]
mod derived_composition_and_registry;
pub use derived_composition_and_registry::*;

#[path = "../🧭️taxonomy-mounts/🦀️.rs"]
mod taxonomy_mounts;
pub use taxonomy_mounts::{export, import};

#[path = "../🧿️image-hub/🦀️.rs"]
pub mod image_hub;

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
#[cfg(test)]
#[path = "🧪️tests/🔀️mesh/🦀️.rs"]
mod mesh_tests;
#[cfg(test)]
#[path = "../🧪️tests/🔬️dwg-import/🦀️.rs"]
mod dwg_import_tests;
#[cfg(test)]
#[path = "../🧿️image-hub/🧪️tests/🦀️.rs"]
mod image_hub_tests;
//#endregion 🧪️Tests
