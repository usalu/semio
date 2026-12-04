//! 🥣️ Public Raster model laws mounted beside their authored fixtures.

#![cfg(test)]

extern crate semio_os_kernel as protocol;

#[path = "../../🔑️content-hash/🧪️tests/🦀️.rs"]
mod image_content_hash_tests;
#[path = "../../🖼️asset-content-and-patch/🪪️identity/🧪️tests/🦀️.rs"]
mod asset_identity_tests;
#[path = "../../💡️inferences/🧪️tests/🔬️unit/🦀️.rs"]
mod model_inference_tests;
#[path = "../../💡️inferences/🧭topology/🧪️tests/🔬️unit/🦀️.rs"]
mod model_topology_tests;
#[path = "../../🎯️selection/📦️coverage/🔁️codec/🧪️tests/🦀️.rs"]
mod selection_codec_tests;
#[path = "../../🎯️selection/📦️coverage/🧵️builder/🧪️tests/🦀️.rs"]
mod selection_builder_tests;
#[path = "../../🎯️selection/📦️coverage/🛬️receiving/🧪️tests/🦀️.rs"]
mod selection_receiving_tests;

#[path = "../../🖼️image-payload/🧪️tests/🦀️.rs"]
mod image_payload_tests;
