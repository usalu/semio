//! 🥣️ Companion tests of the mesh document: tessellation reservation, metadata, channel, projection, normal, polygon and ownership laws.
#![cfg(test)]

use semio_framework_test_fixtures::fixture_path;

pub use semio_framework_3d_mesh_document::*;
pub(crate) use semio_framework_3d_testing_support as test_support;

pub(crate) fn fixture_json(relative: &str) -> serde_json::Value {
    let path = fixture_path!("../../..").join(relative);
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|error| panic!("fixture {}: {error}", path.display()))
}

#[path = "../../../🧪️tests/🔬️tessellation/🎟️reservation/🦀️.rs"]
mod tessellation_reservation_tests;
#[path = "../../../🧪️tests/🔬️tessellation/🎨️metadata/🦀️.rs"]
mod tessellation_metadata_tests;
#[path = "../../../🧪️tests/🔬️tessellation/📤️corner/🦀️.rs"]
mod tessellation_corner_tests;
#[path = "../../../🧪️tests/🔬️tessellation/📤️edge/🦀️.rs"]
mod tessellation_edge_tests;
#[path = "../../../🧪️tests/🔬️tessellation/📤️triangle/🦀️.rs"]
mod tessellation_triangle_tests;
#[path = "../../../🧪️tests/🔬️tessellation/🎨️projection/🦀️.rs"]
mod tessellation_projection_tests;
#[path = "../../../🧪️tests/🔬️tessellation/🧭️face/🦀️.rs"]
mod tessellation_face_tests;
#[path = "../../../🧪️tests/🔬️tessellation/⏱️normal/🦀️.rs"]
mod tessellation_normal_tests;
#[path = "../../../🧪️tests/🔬️tessellation/⏱️polygons/🦀️.rs"]
mod tessellation_polygon_tests;
#[path = "../../../🧪️tests/🔬️tessellation/🎨️channels/🦀️.rs"]
mod tessellation_channel_tests;
#[path = "../../../🧪️tests/🔬️tessellation/📦️ownership/🦀️.rs"]
mod ownership_tests;
