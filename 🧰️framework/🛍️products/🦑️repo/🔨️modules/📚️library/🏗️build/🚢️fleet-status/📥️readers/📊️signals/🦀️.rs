//! 📊️ The readers of the fleet status that report what a native collector of its own measures: the drift of the sealed outputs, the rates of the metrics, the broken crates and the scheduler queue.
//!
//! @see ../🦀️.rs the readers and their runner

#![cfg_attr(windows, feature(windows_by_handle))]

use context::Context;

#[path = "🧭️native/🦀️.rs"]
pub mod native;
#[path = "../🏛️sealed/🦀️.rs"]
pub mod sealed;
#[path = "../🪟️rates/🦀️.rs"]
pub mod rates;
#[path = "../💥️broken/🦀️.rs"]
pub mod broken;
#[path = "../🗓️scheduler/🦀️.rs"]
pub mod scheduler;
