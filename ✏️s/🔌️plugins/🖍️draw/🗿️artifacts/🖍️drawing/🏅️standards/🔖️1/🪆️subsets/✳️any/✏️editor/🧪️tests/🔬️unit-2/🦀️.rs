//! 🔬️ Drawing editor unit laws of the second unit context: nodes, envelopes, pointers and the clipboard runtime, over the shared prelude and harness.

#[path = "../🔬️unit/🧬️prelude/🦀️.rs"]
pub mod prelude;
pub use prelude::context;
use prelude::*;

#[path = "../🔬️unit/🧩️harness/🦀️.rs"]
mod harness;
use harness::*;

#[path = "🔷️node-laws/🦀️.rs"]
mod node_laws;
#[path = "✉️envelope-laws/🦀️.rs"]
mod envelope_laws;
#[path = "👆️pointer-laws/🦀️.rs"]
mod pointer_laws;
#[path = "../../📋️clipboard/🧪️tests/🪟️runtime/🦀️.rs"]
mod clipboard_runtime;
