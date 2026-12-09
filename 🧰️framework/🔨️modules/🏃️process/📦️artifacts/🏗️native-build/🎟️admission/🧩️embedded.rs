//! 🧩️ The scheduler embedded in `repo`, which is its own `RUSTC_WRAPPER` inside a native Cargo session: the scheduler of `🦀️.rs` without the build-time source digest only the standalone executable carries.
//! @see 🚪️standalone.rs

#![cfg_attr(windows, feature(windows_process_extensions_raw_attribute))]
#![allow(dead_code, clippy::all)]

#[path = "🦀️.rs"]
pub mod scheduler;
