//! 🥣️ Companion laws of the Raster snapshot and mutation codecs. The test files stay at their taxonomy nodes and are mounted here.

#![cfg(test)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "../../💾️binary/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs"]
mod io_binary_snapshot_tests;
#[path = "../../🪶️sqlite/📸️snapshot/🧪️tests/🦀️.rs"]
mod io_sqlite_snapshot_tests;
#[path = "../../💾️binary/🧬️mutations/🧪️tests/🔬️unit/🦀️.rs"]
mod binary_tests;
#[path = "../../📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs"]
mod io_text_snapshot_tests;
