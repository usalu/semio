//! 🪟️ Puzzle3d editor window laws — UI scope, utilities, world selection, history references, kit in-port, convergence and close.

#![allow(clippy::result_large_err)]

include!("../🧰️prelude/🦀️.rs");

#[path = "../🧰️context/🦀️.rs"]
pub mod context;
use context::*;

include!("🎯️scope-and-utility-laws/🦀️.rs");

include!("🖱️world-selection-laws/🦀️.rs");

include!("🧾️history-kit-close-laws/🦀️.rs");
