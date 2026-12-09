//! ⏱️ latency-tests of `semio-s-artifact-bim-model`: the per-tool interaction latency suite of the gesture editor, carved out of the gestures tests so that each crate fits its source boundary.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;
extern crate semio_framework_value_derive as value_derive;

#[path = "🪞️mirror/🦀️.rs"]
mod mirror;
pub use mirror::*;
