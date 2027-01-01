//! ✏️ Nest3D editor placement operations and document panels.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as protocol;

pub use semio_s_artifact_nest_3d_config::editor::nest3d::config;
pub use semio_s_artifact_nest_3d_mut_any::{schema, Nest3dMutation, Nest3dSnapshot};
pub use semio_s_artifact_nest_3d_run::problem;
pub use semio_s_artifact_nest_3d_scene::scene;

#[cfg(test)]
use semio_s_artifact_nest_3d_v1::examples;

#[path = "."]
pub mod panels {
    #[path = "../../📌️panels/🗿️artifact/🦀️.rs"]
    pub mod artifact;
    #[path = "../../📌️panels/🔍️inspection/🦀️.rs"]
    pub mod inspection;
}

#[path = "../../🧮️operations/🦀️.rs"]
pub mod operations;

#[path = "../../📋️actions/🦀️.rs"]
pub mod actions;
