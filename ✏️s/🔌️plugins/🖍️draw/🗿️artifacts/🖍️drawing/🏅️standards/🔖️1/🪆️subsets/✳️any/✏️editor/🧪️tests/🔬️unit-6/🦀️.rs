//! 🔬️ Drawing editor unit laws: canvas, panel and window laws, over the shared prelude and harness.

#[path = "../🔬️unit/🧬️prelude/🦀️.rs"]
pub mod prelude;
pub use prelude::context;
use prelude::*;

#[path = "../🔬️unit/🧩️harness/🦀️.rs"]
mod harness;
use harness::*;

#[path = "../🔬️unit/🖼️canvas-laws/🦀️.rs"]
mod canvas_laws;
#[path = "../🔬️unit/🪟️window-laws/🦀️.rs"]
mod window_laws;
