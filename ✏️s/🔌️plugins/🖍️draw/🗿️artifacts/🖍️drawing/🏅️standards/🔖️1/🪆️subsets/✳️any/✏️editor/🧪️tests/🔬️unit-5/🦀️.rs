//! 🔬️ Drawing editor unit laws: command and image import laws and the history edit sweeps, over the shared prelude and harness.

#[path = "../🔬️unit/🧬️prelude/🦀️.rs"]
pub mod prelude;
pub use prelude::context;
use prelude::*;

#[path = "../🔬️unit/🧩️harness/🦀️.rs"]
mod harness;
use harness::*;

semio_plugin::history_edit_acceptance_law!("draw", DrawingPlayApp, || semio_plugin::App { definition: create_drawing_app(), examples: Vec::new() }, "../../../../../../../../..");

#[path = "../🔬️unit/⌨️command-laws/🦀️.rs"]
mod command_laws;
#[path = "../🔬️unit/🖼️image-import-laws/🦀️.rs"]
mod image_import_laws;
