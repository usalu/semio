//! 🛰️ Where a point lies in a boundary representation: face loop UV polygons, closest points, bounding volume
//! hierarchies, point classification and planar sections, with the closed-form test oracle. Trim classification, the
//! closest point and the face hierarchy close over each other. `semio-framework-3d-brep-queries` re-exports every module
//! under its own paths and measures on top of them.

#[path = "🌳bounding-volume/🦀️.rs"]
pub mod bounding_volume;
#[path = "🏷️classification/🦀️.rs"]
pub mod classification;
#[path = "🧭️face-samples-and-closest-point/🦀️.rs"]
pub mod face_samples_and_closest_point;
#[path = "🔮️oracle/🦀️.rs"]
pub mod oracle;
#[path = "✂️planar-section/🦀️.rs"]
pub mod planar_section;
#[path = "🗺️uv-polygons/🦀️.rs"]
pub mod uv_polygons;
