//! 🥣️ Companion test crate of the raster artifact crates: the full-stack laws that reach from the model through the vocabulary, the codecs and the host. The test files stay at their taxonomy nodes and are mounted here.

#![cfg(test)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "../../🧬️schema/🧪️tests/🔒️protection/🦀️.rs"]
mod model_protection_tests;
#[path = "../../🧬️schema/🧪️tests/🔬️boot-document/🦀️.rs"]
mod model_boot_document_tests;
#[path = "../../🧬️schema/🧪️tests/🖼️decoded-image/🦀️.rs"]
mod model_decoded_image_tests;
#[path = "../../🧬️schema/🔺️diff/🧪️tests/🔬️asset-capacity-vectors/🦀️.rs"]
mod diff_asset_capacity_vectors;
#[path = "../../🧬️schema/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs"]
mod mutations_tests;
#[path = "../../🧬️schema/🧬️mutations/🧪️tests/🧪️stroke-history/🦀️.rs"]
mod stroke_history_tests;

#[path = "../../✏️editor/🧪️tests/🔬️unit/🧰️context/🦀️.rs"]
mod context;
#[path = "../../✏️editor/📤️export/🧪️tests/🦀️.rs"]
mod media_export_tests;
