//! 🏷️ Raster layer property mutations: visibility, lock, opacity, blend mode, clipping, adjustment kind and parameter, transform, and the document's canvas and guides.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;

//#region 🪢️TaxonomyMounts
#[path = "../🎚️change-layer-adjustment-kind/🦀️.rs"]
pub mod change_layer_adjustment_kind;
#[path = "../🎛️change-layer-adjustment-parameter/🦀️.rs"]
pub mod change_layer_adjustment_parameter;
#[path = "../🎨change-layer-blend-mode/🦀️.rs"]
pub mod change_layer_blend_mode;
#[path = "../🔒️change-layer-locked/🦀️.rs"]
pub mod change_layer_locked;
#[path = "../🖼️change-canvas/🦀️.rs"]
pub mod change_canvas;
#[path = "../📏️change-guides/🦀️.rs"]
pub mod change_guides;
#[path = "../✂️change-layer-clipping/🦀️.rs"]
pub mod change_layer_clipping;
#[path = "../🔒️change-layer-alpha-locked/🦀️.rs"]
pub mod change_layer_alpha_locked;
#[path = "../🌫️change-layer-opacity/🦀️.rs"]
pub mod change_layer_opacity;
#[path = "../📐️change-layer-transform/🦀️.rs"]
pub mod change_layer_transform;
#[path = "../👁️change-layer-visible/🦀️.rs"]
pub mod change_layer_visible;
//#endregion 🪢️TaxonomyMounts
