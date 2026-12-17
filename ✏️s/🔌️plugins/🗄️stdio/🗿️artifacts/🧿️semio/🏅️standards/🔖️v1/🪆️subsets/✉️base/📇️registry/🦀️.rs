//! 📇️ Semio base wildcard IO registration.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

pub mod schema {
    pub use semio_s_artifact_stdio_semio_schema::schema::*;
    pub use semio_s_artifact_stdio_semio_snapshot::schema::snapshot;
    pub use semio_s_artifact_stdio_semio_inferences::schema::{diff,inferences};
    pub use semio_s_artifact_stdio_semio_editor::schema::mutations;
}

#[path = "../🚪️io/🦀️.rs"]
pub mod io;
