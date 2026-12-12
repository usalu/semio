//! 🎚️ Puzzle3d editor option laws — window options, fill, distribution and gumball.

#![allow(clippy::result_large_err)]

include!("../🧰️prelude/🦀️.rs");

#[path = "../🧰️context/🦀️.rs"]
pub mod context;
use context::*;

include!("🪟️window-option-laws/🦀️.rs");

include!("🪣️fill-and-distribution-laws/🦀️.rs");

include!("🎛️gumball-laws/🦀️.rs");
