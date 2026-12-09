//! 🪟️ The standard windows suite (checks, outliner, properties), run against the public editor surface.

pub use semio_s_artifact_norm_din18599_editor::*;

#[path = "."]
pub(crate) mod unit_tests {
    #[path = "../🧰️context/🦀️.rs"]
    pub(crate) mod context;
}

#[path = "../../🪟️windows/🧰️standard/🧪️tests/🔬️unit/🦀️.rs"]
mod standard_window_tests;
