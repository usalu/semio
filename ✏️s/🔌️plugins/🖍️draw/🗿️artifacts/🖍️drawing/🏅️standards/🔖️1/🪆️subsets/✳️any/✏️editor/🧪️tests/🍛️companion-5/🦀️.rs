//! 🥣️ Companion test crate of `semio-s-artifact-draw-drawing-editor`: command and image import laws and the history edit sweeps. The test files stay at their taxonomy nodes and are mounted here.

#![cfg(test)]
#![recursion_limit = "256"]
#![allow(unused_imports, dead_code)]

use semio_framework_value_testing_allocator as _;

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "../🔬️unit-5/🦀️.rs"]
pub mod unit_tests;
