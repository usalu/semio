//! 🧵️ Edge-level linework of projected geometry: line cleanup, mesh topology and the mean colour of a texture. The sources
//! stay at their taxonomy nodes; `semio-renderer-projected-linework` re-exports these modules under their own names.

#[path = "../🧹️cleanup/🦀️.rs"]
pub mod cleanup;

#[path = "../🎨️texture-mean/🦀️.rs"]
pub mod texture_mean;

#[path = "../🕸️topology/🦀️.rs"]
pub mod topology;

/// 🔑️ Hash tables shared with the crate that re-exports this one.
#[path = "../🔑️hash/🦀️.rs"]
pub mod hash;
