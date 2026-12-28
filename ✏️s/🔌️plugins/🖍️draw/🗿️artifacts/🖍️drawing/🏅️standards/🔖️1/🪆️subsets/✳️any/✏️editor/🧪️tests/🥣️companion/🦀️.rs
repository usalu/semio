//! 🥣️ Companion test crate of `semio-s-artifact-draw-drawing-editor`: the archive-load and check-in laws with their fixtures. The test files stay at their taxonomy nodes and are mounted here in the module nest the parent used.

#![cfg(test)]
#![recursion_limit = "256"]

use semio_framework_value_testing_allocator as _;

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "../🔬️archive-load/🦀️.rs"]
pub mod archive_load_tests;
#[path = "../🔬️unit-context/🦀️.rs"]
pub mod unit_tests;
