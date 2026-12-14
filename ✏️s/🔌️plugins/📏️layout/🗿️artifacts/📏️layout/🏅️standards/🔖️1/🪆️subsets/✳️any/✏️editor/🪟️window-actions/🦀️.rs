//! 🪟️ Window-scoped Layout actions.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;

pub use semio_s_artifact_layout_layout_editor_commands_2::{config, faults};
#[path = "../🎮️commands/☑️set-window-option/🦀️.rs"]
pub mod set_window_option;
#[path = "../🎮️commands/🔭️zoom-to-page/🦀️.rs"]
pub mod zoom_to_page;
#[path = "../🎮️commands/🎯️zoom-to-selection/🦀️.rs"]
pub mod zoom_to_selection;
