//! 🧱️ Drawing scene core: the authored document prepared into a typed plan, with text layout, keys and identities.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
#[cfg(test)]
use semio_framework_value_testing_allocator as _;

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;

//#region 🪢️TaxonomyMounts
#[path = "../🎬️scene/🪪️identity/🦀️.rs"]
pub mod identity;
#[path = "../🎬️scene/🔑️keys/🦀️.rs"]
pub mod keys;
#[path = "../🎬️scene/📋️prepare/🦀️.rs"]
pub mod preparation;
pub use semio_s_artifact_draw_drawing_scene_support::{picture,raster};
#[path = "../🎬️scene/🧹️retire/🦀️.rs"]
pub mod retirement;
#[path = "../🎬️scene/🔤️text/🦀️.rs"]
pub mod text;
//#endregion 🪢️TaxonomyMounts
