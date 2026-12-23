//! 🥣️ Companion test crate of the closed Raster mutation vocabulary: every variant through the codecs, the diff and the store. The test files stay at their taxonomy nodes and are mounted here.

#![cfg(test)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "../🔬️unit/🦀️.rs"]
mod mutations_tests;
