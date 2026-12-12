//! 📥️ Puzzle3d editor snapshot exchange, camera, settings, document and leftover-selection laws.

#![allow(clippy::result_large_err)]

include!("../🧰️prelude/🦀️.rs");

#[path = "../🧰️context/🦀️.rs"]
pub mod context;
use context::*;

include!("📥️snapshot-exchange-laws/🦀️.rs");

include!("🧲️leftover-selection-laws/🦀️.rs");

include!("📷️camera-and-settings-laws/🦀️.rs");

include!("🔬️document-laws/🦀️.rs");
