//! 🎬️ Drawing scene: preparation, paint, raster, booleans, trace and text of the flattened drawing scene.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
#[cfg(test)]
use semio_framework_value_testing_allocator as _;

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;


//#region 🪢️TaxonomyMounts
#[path = "🔀️booleans/🦀️.rs"]
pub mod booleans;
#[path = "🎀️decoration/🦀️.rs"]
pub mod decoration;
#[path = "📋️prepare/🧵️jobs/🦀️.rs"]
pub mod preparation;
pub use semio_s_artifact_draw_drawing_scene_core::{identity, keys, retirement, text};
pub use semio_s_artifact_draw_drawing_scene_support::{picture,raster};
#[cfg(test)]
#[allow(dead_code)]
#[path = "🧱️paged-nodes/🦀️.rs"]
mod paged_nodes;
#[cfg(test)]
#[allow(dead_code)]
#[path = "📋️prepare/🗂️id-index/🦀️.rs"]
mod id_index;
#[cfg(test)]
#[allow(dead_code)]
#[path = "🧩️tiles/🦀️.rs"]
mod tiles;
#[path = "🔍️trace/🦀️.rs"]
pub mod trace;
#[path = "👁️view/🦀️.rs"]
pub mod view;
//#endregion 🪢️TaxonomyMounts
