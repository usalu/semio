//! 📐️ Projected geometry for bounded vector rendering.

#[path = "🧊️brep/🦀️.rs"]
pub mod brep;

#[path = "🧹️cleanup/🦀️.rs"]
pub mod cleanup;

#[path = "🎞️frustum/🦀️.rs"]
pub mod frustum;

#[path = "🕶️visibility/🦀️.rs"]
pub mod visibility;

#[path = "✂️intersections/🦀️.rs"]
pub mod intersections;

#[path = "🗺️regions/🦀️.rs"]
pub mod regions;

#[path = "🎨️texture-mean/🦀️.rs"]
pub mod texture_mean;

#[path = "🕸️topology/🦀️.rs"]
pub mod topology;

#[path = "🔪️section/🦀️.rs"]
pub mod section;

#[path = "🔑️hash/🦀️.rs"]
mod hash;

#[path = "🧩️union/🦀️.rs"]
pub mod union;

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
