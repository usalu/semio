//! 🥣️ White-box laws for retained Raster command work.
#![cfg(test)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
use semio_s_artifact_raster_raster_editor_commands::{commands,RasterCommand};
use semio_s_artifact_raster_raster_editor_session::{config,selection};
use config::{RasterConfig,RasterConfigMutation};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;
#[path = "../../🎯️select-pixels/🦀️.rs"]
mod select_pixels;
#[path = "../../🖼️pixel-edit/🦀️.rs"]
mod pixel_edit;
