//! 🥣️ Companion test crate of the raster artifact crates: the model and diff laws that reach into the vocabulary and the codecs. The test files stay at their taxonomy nodes and are mounted here.

#![cfg(test)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "../../🧬️schema/🧪️tests/🔒️protection/🦀️.rs"]
mod model_protection_tests;
#[path = "../../🧬️schema/🧪️tests/🔬️boot-document/🦀️.rs"]
mod model_boot_document_tests;
#[path = "../../📚️examples/🌅️sunset/🧪️tests/🧩️example/🦀️.rs"]
mod sunset_example_tests;
#[path = "../../🧬️schema/🧪️tests/🖼️decoded-image/🦀️.rs"]
mod model_decoded_image_tests;
#[path = "../../🧬️schema/🔺️diff/🧪️tests/🔬️asset-capacity-vectors/🦀️.rs"]
mod diff_asset_capacity_vectors;
