//! 👁️ Presentation and interchange for the Nest3D standard 1 subset.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

pub use semio_s_artifact_nest_3d_mut_any::{schema, Nest3dMutation, Nest3dSnapshot};
pub use semio_s_artifact_nest_3d_run::problem;
pub use semio_s_artifact_nest_3d_scene::scene;

#[path = "../../📚️examples/🦀️.rs"]
pub mod examples;
#[path = "../../🚪️io/🦀️.rs"]
pub mod io;
#[path = "../../👁️viewer/🦀️.rs"]
pub mod nest3d;
