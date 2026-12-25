//! 🏃️ `semio-s-artifact-nest-3d-run`: the engine mapping, the solve inference, the nest tool run and the 3D scene.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

pub use semio_s_artifact_nest_3d_mut_any::{diff, schema, Nest3dMutation, Nest3dSnapshot};

#[path = "."]
pub mod io {
    pub use semio_s_artifact_nest_3d_mut_any::io::{binary, sqlite, text};
    #[path = "../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🧵️mesh-formats/🦀️.rs"]
    pub mod mesh_formats;
    #[path = "../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🦀️.rs"]
    pub mod import;
    #[path = "../../../🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🦀️.rs"]
    pub mod export;
}

#[path = "../../🧮️problem/🦀️.rs"]
pub mod problem;
#[path = "../../🏠️host/🦀️.rs"]
pub mod host;
#[path = "../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪺️nest/🦀️.rs"]
pub mod nest;
#[path = "../../../🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🖼️scene/🦀️.rs"]
pub mod scene;
