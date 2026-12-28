//! 🔭️ Raster view, brush and colour commands: camera zoom, hardness steps, colour reset, session setters and the
//! publication contracts of the retained routes.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

use semio_s_artifact_raster_raster_editor_session::config;
use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

#[path = "📇️contracts/🦀️.rs"]
pub mod contracts;

/// 🏷️ A raster tool refusal under its named code `raster.<area>.<name>`.
pub fn raster_fault(code: &'static str) -> semio_plugin::Fault {
    semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new(code), code)
}

#[path = "."]
pub mod commands {
    #[path = "🖌️hardness/🦀️.rs"]
    pub mod hardness;
    pub use hardness::{decrease_brush_hardness, increase_brush_hardness};
    #[path = "🖊️brush-presets/🦀️.rs"]
    pub mod brush_presets;
    pub use brush_presets::{next_brush_preset, previous_brush_preset};
    #[path = "♻️reset-colors/🦀️.rs"]
    pub mod reset_colors;
    #[path = "../🎨️set-brush-color/🦀️.rs"]
    pub mod set_brush_color;
    #[path = "../🌫️set-brush-opacity/🦀️.rs"]
    pub mod set_brush_opacity;
    #[path = "../🖥️set-composite-viewport/🦀️.rs"]
    pub mod set_composite_viewport;
    #[path = "../🌊️set-fill-tolerance/🦀️.rs"]
    pub mod set_fill_tolerance;
    #[path = "../📐️set-image-grid/🦀️.rs"]
    pub mod set_image_grid;
    #[path = "../🎭️set-mask-value/🦀️.rs"]
    pub mod set_mask_value;
    #[path = "../🎯️set-selection-merge/🦀️.rs"]
    pub mod set_selection_merge;
    #[path = "../🪄️set-selection-radius/🦀️.rs"]
    pub mod set_selection_radius;
    #[path = "🔭️zoom/🦀️.rs"]
    pub mod zoom;
    pub use zoom::{zoom_in, zoom_out, zoom_to_actual_size, zoom_to_fit};
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
