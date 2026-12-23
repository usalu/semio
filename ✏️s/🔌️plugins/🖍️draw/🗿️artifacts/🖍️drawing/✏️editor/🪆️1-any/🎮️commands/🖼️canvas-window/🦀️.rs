//! 🖼️ The canvas window of the edit mode: its render, over the session and the gestures of the crates below, whose items it
//! re-exports at their former paths.

#![allow(clippy::result_large_err)]
#![allow(unexpected_cfgs)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;

pub use semio_s_artifact_draw_drawing_editor_session::*;

#[path = "."]
pub mod modes {
    #[path = "../../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🦀️.rs"]
    pub mod edit;
}
