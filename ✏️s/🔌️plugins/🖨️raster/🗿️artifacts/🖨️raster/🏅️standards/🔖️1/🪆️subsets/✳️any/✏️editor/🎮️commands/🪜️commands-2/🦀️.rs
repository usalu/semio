//! 🪜️ Raster editor commands: the closed `RasterCommand` channel and every command payload behind it (part 2).
//!
//! 🔗 The session state and the edit modes arrive from their own crates; the retained work types name no concrete app, so this layer needs nothing from the app that dispatches it.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;

use semio_s_artifact_raster_raster_editor_modes::modes;
use semio_s_artifact_raster_raster_editor_session::config::{RasterConfig, RasterConfigMutation};
use semio_s_artifact_raster_raster_editor_session::{config, duplicate_layer_plan, layer_selection, merge_down_plan, raster_reset_document_effect, selection};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot;
use semio_s_artifact_raster_raster_mutations::RasterMutation;

/// 🖌️ The next brush diameter one keyboard step up or down, inside 1..=2048.
fn stepped_brush_size(size: f64, grow: bool) -> f64 {
    let at = if grow { size } else { size - 1.0 };
    let step = if at < 10.0 { 1.0 } else if at < 50.0 { 5.0 } else if at < 100.0 { 10.0 } else if at < 200.0 { 25.0 } else { 50.0 };
    (if grow { size + step } else { size - step }).clamp(1.0, 2048.0)
}

/// 🎯️ One pathless `selectPixels` intent (`all`, `none`, `invert`) on a layer and paint target.
fn selection_method_effect(layer_id: &str, target: &str, method: &str) -> semio_framework::kernel::Effect {
    let text = |value: &str| semio_framework_pack_json::Value::String(value.into());
    let args = semio_framework_pack_json::object([("layerId".into(), text(layer_id)), ("target".into(), text(target)), ("method".into(), text(method))]);
    semio_framework::kernel::Effect::DispatchAction { req: semio_plugin::RequestId(0), action: "selectPixels".into(), args: Some(semio_framework_pack_json::to_dsl_value(&args)), delay_ms: 0 }
}

#[path = "."]
pub mod commands {
    #[path = "../➕️add-layer/🦀️.rs"]
    pub mod add_layer;
    #[path = "../📷️camera/🦀️.rs"]
    pub mod camera;
    #[path = "../🗑️delete-layer/🦀️.rs"]
    pub mod delete_layer;
    #[path = "../📥️drop-layer-kind/🦀️.rs"]
    pub mod drop_layer_kind;
    #[path = "../📋️duplicate-layer/🦀️.rs"]
    pub mod duplicate_layer;
    #[path = "../📤️export-png/🦀️.rs"]
    pub mod export_png;
    #[path = "../📥️import-png/🦀️.rs"]
    pub mod import_png;
    #[path = "../🚚️move-layer/🦀️.rs"]
    pub mod move_layer;
    #[path = "../🩹️patch-layer/🦀️.rs"]
    pub mod patch_layer;
    #[path = "../🧵️patch-layers/🦀️.rs"]
    pub mod patch_layers;
    #[path = "../🎬️set-active-example/🦀️.rs"]
    pub mod set_active_example;
    #[path = "../🖌️set-brush-hardness/🦀️.rs"]
    pub mod set_brush_hardness;
    #[path = "../📏️set-brush-size/🦀️.rs"]
    pub mod set_brush_size;
    #[path = "../👓️set-layer-visible/🦀️.rs"]
    pub mod set_layer_visible;
    #[path = "../🎯️recenter-composite/🦀️.rs"]
    pub mod recenter_composite;
    #[path = "../🎭️set-paint-target/🦀️.rs"]
    pub mod set_paint_target;
    #[path = "../👁️toggle-layer-visible/🦀️.rs"]
    pub mod toggle_layer_visible;
    #[path = "../🧹️delete-selection/🦀️.rs"]
    pub mod delete_selection;
    #[path = "../📑️duplicate-selection/🦀️.rs"]
    pub mod duplicate_selection;
    #[path = "../🔳️select-all-pixels/🦀️.rs"]
    pub mod select_all_pixels;
    #[path = "../⬜️deselect-pixels/🦀️.rs"]
    pub mod deselect_pixels;
    #[path = "../🔲️invert-pixel-selection/🦀️.rs"]
    pub mod invert_pixel_selection;
    #[path = "../➕️increase-brush-size/🦀️.rs"]
    pub mod increase_brush_size;
    #[path = "../➖️decrease-brush-size/🦀️.rs"]
    pub mod decrease_brush_size;
    #[path = "../🔀️swap-colors/🦀️.rs"]
    pub mod swap_colors;
    #[path = "../🎨️set-secondary-color/🦀️.rs"]
    pub mod set_secondary_color;
}
