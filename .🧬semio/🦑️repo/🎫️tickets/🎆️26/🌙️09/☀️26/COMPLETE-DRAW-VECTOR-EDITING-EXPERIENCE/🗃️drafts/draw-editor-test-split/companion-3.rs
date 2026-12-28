//! 🍲️ Companion test crate of `semio-s-artifact-draw-drawing-editor`: the selection, two-editor and rerun laws over the shared unit context. The test files stay at their taxonomy nodes and are mounted here.

#![cfg(test)]
#![recursion_limit = "256"]

use semio_framework_value_testing_allocator as _;

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "../🔬️unit-3/🦀️.rs"]
pub mod unit_tests_3;
