//! 🔬️ Drawing editor unit laws of the shared unit context: gestures, canvas and panels, utilities, windows, selection and commands.

#[path = "🧬️prelude/🦀️.rs"]
pub mod prelude;
pub use prelude::context;
use prelude::*;

#[path = "🧩️harness/🦀️.rs"]
mod harness;
use harness::*;

semio_plugin::history_edit_acceptance_law!("draw", DrawingPlayApp, || semio_plugin::App { definition: create_drawing_app(), examples: Vec::new() }, "../../../../../../../../..");

#[path = "✋️gesture-laws/🦀️.rs"]
mod gesture_laws;
#[path = "🖼️canvas-laws/🦀️.rs"]
mod canvas_laws;
#[path = "🧰️utility-laws/🦀️.rs"]
mod utility_laws;
#[path = "🪟️window-laws/🦀️.rs"]
mod window_laws;
#[path = "🎛️selection-laws/🦀️.rs"]
mod selection_laws;
#[path = "⌨️command-laws/🦀️.rs"]
mod command_laws;
#[path = "👯️two-editor-laws/🦀️.rs"]
mod two_editor_laws;
