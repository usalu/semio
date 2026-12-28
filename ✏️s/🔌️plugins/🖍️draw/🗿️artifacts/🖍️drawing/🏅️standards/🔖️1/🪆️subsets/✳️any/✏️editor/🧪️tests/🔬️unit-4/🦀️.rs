//! 🔬️ Drawing editor unit laws: gesture and utility laws, the fill laws among them, over the shared prelude and harness.

#[path = "../🔬️unit/🧬️prelude/🦀️.rs"]
pub mod prelude;
pub use prelude::context;
use prelude::*;

#[path = "../🔬️unit/🧩️harness/🦀️.rs"]
mod harness;
use harness::*;

#[path = "../🔬️unit/✋️gesture-laws/🦀️.rs"]
mod gesture_laws;
#[path = "../🔬️unit/🧰️utility-laws/🦀️.rs"]
mod utility_laws;
#[path = "../🔬️unit/🚪️reach-laws/🦀️.rs"]
mod reach_laws;
