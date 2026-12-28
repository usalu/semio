//! 🪜️ Raster editor commands (part 3): the opaque pixel selection.
//!
//! 🔗 The session state arrives from its own crate; the root command crate declares the `RasterCommand` rows.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;

use semio_s_artifact_raster_raster_editor_commands_2::selection_method_effect;
use semio_s_artifact_raster_raster_editor_session::config;

#[path = "."]
pub mod commands {
    #[path = "../🫥️select-opaque-pixels/🦀️.rs"]
    pub mod select_opaque_pixels;
}
