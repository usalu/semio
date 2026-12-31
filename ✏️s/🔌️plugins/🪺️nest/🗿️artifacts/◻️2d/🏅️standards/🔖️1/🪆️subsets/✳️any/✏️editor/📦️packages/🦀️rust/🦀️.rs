//! ✏️ Nest2D editor placement operations and document panels.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as protocol;

pub use semio_s_artifact_nest_2d_config::editor::nest2d::config;
pub use semio_s_artifact_nest_2d_v1::{inferences, scene, schema, Nest2dSnapshot};
#[cfg(test)]
use semio_s_artifact_nest_2d_v1::{examples, mutations};

#[path = "."]
pub mod panels {
    #[path = "../../📌️panels/🗿️artifact/🦀️.rs"]
    pub mod artifact;
    #[path = "../../📌️panels/🔍️inspection/🦀️.rs"]
    pub mod inspection;
}

#[path = "../../🧾️command-enum/🗂️catalogue/🦀️.rs"]
pub mod catalogue;

#[path = "../../🧮️operations/🦀️.rs"]
pub mod operations;

#[path = "."]
pub mod windows {
    #[path = "../../🎭️modes/✏️edit/🪟️windows/📦️inventory/🦀️.rs"]
    mod inventory;
    #[path = "../../🎭️modes/✏️edit/🪟️windows/🗺️layout/🦀️.rs"]
    pub mod layout;
    #[path = "../../🎭️modes/✏️edit/🪟️windows/🧩️parts/🦀️.rs"]
    pub mod parts;
    #[path = "../../🎭️modes/✏️edit/🪟️windows/🟫️stock/🦀️.rs"]
    pub mod stock;

    #[cfg(test)]
    #[path = "../../🎭️modes/✏️edit/🪟️windows/🧪️tests/🔬️unit/🦀️.rs"]
    mod tests;
}
