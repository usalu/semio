//! 🪢️ Layout editor commands: the page and frame patch commands (part 4).

#![allow(clippy::result_large_err)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as schema;

pub use semio_s_artifact_layout_layout_editor_commands_2::{cards, config, faults, native_open, NATIVE_PLACEMENTS};
#[path = "../🎮️commands/🧵️patch-page/🦀️.rs"]
pub mod patch_page;
#[path = "../🎮️commands/🩹️patch-frame/🦀️.rs"]
pub mod patch_frame;
