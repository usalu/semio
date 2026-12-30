//! 📐️ Projected geometry for bounded vector rendering.

use semio_renderer_projected_linework_edges::hash;
pub use semio_renderer_projected_linework_edges::{cleanup, texture_mean, topology};

#[path = "🧊️brep/🦀️.rs"]
pub mod brep;

#[path = "🎞️frustum/🦀️.rs"]
pub mod frustum;

#[path = "🕶️visibility/🦀️.rs"]
pub mod visibility;

#[path = "✂️intersections/🦀️.rs"]
pub mod intersections;

#[path = "🗺️regions/🦀️.rs"]
pub mod regions;

#[path = "🔪️section/🦀️.rs"]
pub mod section;

#[path = "🧩️union/🦀️.rs"]
pub mod union;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

#[cfg(feature = "triangle-cut")]
#[path = "🔪️triangle-cut/🦀️.rs"]
pub mod triangle_cut;
