//! 🧱️ Drawing geometry base: the modules that need nothing of the geometry crate, which re-exports each under its own name.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
#[cfg(test)]
use semio_framework_value_testing_allocator as _;

//#region 🪢️TaxonomyMounts
#[path = "../🧮️geometry/📏️arrangement/🦀️.rs"]
pub mod arrangement;
#[path = "../🧮️geometry/🖼️artboards/🦀️.rs"]
pub mod artboards;
#[path = "../🧮️geometry/🖌️brush/🦀️.rs"]
pub mod brush;
#[path = "../🧮️geometry/🪡️contours/🦀️.rs"]
pub mod contours;
#[path = "../🧮️geometry/〰️fitting/🦀️.rs"]
pub mod fitting;
#[path = "../🧮️geometry/🌟️generators/🦀️.rs"]
pub mod generators;
#[path = "../🧮️geometry/📏️guides/🦀️.rs"]
pub mod guides;
#[path = "../🧮️geometry/🪆️pick-depth/🦀️.rs"]
pub mod pick_depth;
#[path = "../🧮️geometry/🎯️selection/🦀️.rs"]
pub mod selection;
#[path = "../🧮️geometry/🧲️snapping/🦀️.rs"]
pub mod snapping;
#[path = "../🧮️geometry/💠️symbols/🦀️.rs"]
pub mod symbols;
#[path = "../🧮️geometry/🎚️transform-panel/🦀️.rs"]
pub mod transform_panel;
#[path = "../🧮️geometry/🔭️view/🦀️.rs"]
pub mod view;
//#endregion 🪢️TaxonomyMounts
