//! 👥️ presence of `semio-s-artifact-nest-2d` — the ephemeral shared state crate.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod nest2d {
        #[path = "../../🦀️.rs"]
        pub mod presence;
    }
}
