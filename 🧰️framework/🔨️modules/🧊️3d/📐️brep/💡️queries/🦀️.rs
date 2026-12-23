//! 💡️ Measuring boundary-representation queries of the 3D kernel: mass properties and distances, on top of the
//! bounding volumes, point classification and planar sections of `semio-framework-3d-brep-queries-location`. Intersection, tessellation, validation and analysis are their own crates
//! (`semio-framework-3d-brep-{intersect,tessellation,validation,analysis}`).
//!
//! Crate cut of `semio-framework-3d` (wave E4, `📓️2026-10-14-wave-e4-3d-architect-bim.md`).

pub use semio_framework_3d_brep_queries_location::{bounding_volume, classification, planar_section};
#[path = "📏mass-properties/🦀️.rs"]
pub mod mass_properties;
