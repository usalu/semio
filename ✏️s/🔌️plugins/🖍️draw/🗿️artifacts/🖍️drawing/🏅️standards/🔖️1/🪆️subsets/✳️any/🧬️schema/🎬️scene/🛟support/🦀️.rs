//! 🛟 Raster and scene errors live outside the scene source boundary.
#[cfg(test)]
use semio_framework_value_testing_allocator as _;

#[path = "⚠️error.rs"]
pub mod error;
#[path = "../📷️raster/🦀️.rs"]
pub mod raster;
#[path = "../🖼️picture/🦀️.rs"]
pub mod picture;
