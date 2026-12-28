//! 🔬️ Drawing editor unit laws of the third unit context: selection, two editors and reruns, over the shared prelude and harness.

#[path = "../🔬️unit/🧬️prelude/🦀️.rs"]
pub mod prelude;
pub use prelude::context;
use prelude::*;

#[path = "../🔬️unit/🧩️harness/🦀️.rs"]
mod harness;
use harness::*;

#[path = "../🔬️unit/🎛️selection-laws/🦀️.rs"]
mod selection_laws;
#[path = "../🔬️unit/👯️two-editor-laws/🦀️.rs"]
mod two_editor_laws;
#[path = "../🔬️unit/🔁️rerun-laws/🦀️.rs"]
mod rerun_laws;
