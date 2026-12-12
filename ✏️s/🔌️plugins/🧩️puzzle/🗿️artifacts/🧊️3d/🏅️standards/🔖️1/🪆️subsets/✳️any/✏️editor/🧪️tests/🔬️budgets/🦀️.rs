//! ⏱️ Puzzle3d editor budget laws — session caches, interactive step budgets, menu, engagement, outliner and relocation.

#![allow(clippy::result_large_err)]

include!("../🧰️prelude/🦀️.rs");

#[path = "../🧰️context/🦀️.rs"]
pub mod context;
use context::*;
include!("🎟️session-and-step-budget-laws/🦀️.rs");

include!("🖱️menu-and-engagement-laws/🦀️.rs");
include!("🗂️outliner-and-relocate-laws/🦀️.rs");
