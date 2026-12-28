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
#[path = "."]
mod stroke_samples {
    use semio_s_artifact_raster_raster_mutations_pixels::paint_stroke::{RasterStrokePoint, RASTER_STROKE_MAXIMUM_POINTS};
    use std::mem::size_of;
    #[path = "../../🖌️paint-stroke/🧵️work/📍️samples/🦀️.rs"]
    mod samples;
    mod tests {
        pub(super) fn grant() -> semio_framework_value::RetainedCloneGrant {
            semio_framework_value::RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 32768, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 }
        }
    }
}
