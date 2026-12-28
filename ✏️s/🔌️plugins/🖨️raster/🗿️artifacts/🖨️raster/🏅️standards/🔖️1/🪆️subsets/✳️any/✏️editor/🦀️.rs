//! 🖥️ Raster editor — the `ArtifactEditor` app of the raster artifact, composed from its session, mode, panel and command crates.
//!
//! 🔗 This root is wiring only: the app, its retained command routes, the host action bridge, the media export, the store preparation, and the reserved import each live in their own taxonomy node, the app assembly arrives from its own crate, and the lower layers arrive from their own crates under their original module names.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;

pub use semio_s_artifact_raster_raster_editor_commands::RasterCommand;
/// 🎮️ The command payloads and retained works by command, whichever crate owns them.
pub mod commands {
    pub use semio_s_artifact_raster_raster_editor_commands::commands::*;
    pub mod mask_from_selection {
        pub use semio_s_artifact_raster_raster_editor_commands::commands::mask_from_selection::*;
        pub use semio_s_artifact_raster_raster_editor_mask_work::*;
    }
}
pub use semio_s_artifact_raster_raster_editor_modes::modes;
pub use semio_s_artifact_raster_raster_editor_panels::panels;
pub use semio_s_artifact_raster_raster_editor_session::*;

//#region 🪢️TaxonomyMounts
#[path = "🖥️app/🦀️.rs"]
mod app;
#[path = "🔁️action-bridge/🦀️.rs"]
mod args_bridge;
#[path = "📚️examples/🎬️demo-session/🦀️.rs"]
pub mod demo_session;
#[path = "📤️export/🦀️.rs"]
pub mod media_export;
#[path = "🎞️reserved-import/🦀️.rs"]
mod reserved_import;
#[path = "🧵️retained-commands/🦀️.rs"]
mod retained_commands;
#[path = "🌱️initialization/🦀️.rs"]
pub mod original_genesis;
pub use original_genesis::{RasterNativeRegistration,RasterInstanceDeclarations};
#[path="🎟️resource-policy/🦀️.rs"]
mod resource_policy;
pub use resource_policy::raster_mounted_owner_policy;
//#endregion 🪢️TaxonomyMounts

pub use app::*;
pub use semio_s_artifact_raster_raster_editor_assembly::*;
pub use retained_commands::*;
use reserved_import::*;
use semio_s_artifact_raster_raster_editor_store_preparation as store_preparation;
use store_preparation::*;
