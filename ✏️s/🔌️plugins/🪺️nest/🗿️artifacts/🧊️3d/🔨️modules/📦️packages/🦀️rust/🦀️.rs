//! 🏃️ `semio-s-artifact-nest-3d-run`: the engine mapping, the solve inference, the nest tool run and the 3D scene.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

pub use semio_s_artifact_nest_3d_mut_any::{diff, schema, Nest3dMutation, Nest3dSnapshot};

pub use semio_s_artifact_nest_3d_core::{document_store, io, problem};

#[path = "../../🎯️fill/🦀️.rs"]
pub mod fill;
#[path = "../../🏠️host/🦀️.rs"]
pub mod host;
#[path = "../../../🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🛠️tools/🪺️nest/🦀️.rs"]
pub mod nest;

