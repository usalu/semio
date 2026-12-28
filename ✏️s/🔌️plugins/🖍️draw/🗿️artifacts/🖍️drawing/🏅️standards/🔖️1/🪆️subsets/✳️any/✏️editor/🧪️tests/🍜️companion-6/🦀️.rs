//! 🥣️ Companion test crate of `semio-s-artifact-draw-drawing-editor`: canvas, panel and window laws. The test files stay at their taxonomy nodes and are mounted here.

#![cfg(test)]
#![recursion_limit = "256"]
#![allow(unused_imports, dead_code)]

use semio_framework_value_testing_allocator as _;

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "../🔬️unit-6/🦀️.rs"]
pub mod unit_tests;
#[path = "../../🎭️modes/✏️edit/🪟️windows/🖼️canvas/🎚️config/🧪️tests/🔬️window/🦀️.rs"]
pub mod window_ownership_tests;
