//! 🧩️ Editor unit tests of every window, panel and command, run against the public editor surface.

pub use semio_s_artifact_norm_en1992_editor::*;

#[path = "../🖐️handcrafted/🦀️.rs"]
mod tests_1;

#[path = "../../🎭️modes/✏️edit/🪟️windows/🧰️standard/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_standard;

#[path = "../../🎭️modes/✏️edit/🪟️windows/📈️diagrams/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_4;

#[path = "../../🎭️modes/✏️edit/🪟️windows/🧊️viewport/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_5;

#[path = "../../🎮️commands/☑️selected-check/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_7;

#[path = "../../📌️panels/📚️catalogue/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_8;

#[path = "../../📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_9;

#[path = "../../📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_10;

#[path = "../📚️assets/🦀️.rs"]
mod tests_11;

#[path = "../🔬️unit/🦀️.rs"]
pub(crate) mod unit_tests;
