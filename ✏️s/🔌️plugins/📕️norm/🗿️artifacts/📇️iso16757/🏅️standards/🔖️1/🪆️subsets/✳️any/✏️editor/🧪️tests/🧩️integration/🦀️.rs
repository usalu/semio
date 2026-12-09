//! 🧩️ Editor unit tests of every window, panel and command, run against the public editor surface.

pub use semio_s_artifact_norm_iso16757_editor::*;

#[path = "../../🪟️windows/🧰️standard/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_standard;

#[path = "../../🪟️windows/📈️diagrams/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_4;

#[path = "../../🪟️windows/🧊️viewport/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_5;

#[path = "../../🎮️commands/☑️selected-check/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_7;

#[path = "../../📌️panels/📚️catalogue/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_8;

#[path = "../../📌️panels/🔍️inspection/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_9;

#[path = "../../📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs"]
mod tests_10;

#[path = "../🖐️handcrafted/🦀️.rs"]
mod handcrafted_tests;

#[path = "../🔬️unit/🦀️.rs"]
pub(crate) mod unit_tests;
