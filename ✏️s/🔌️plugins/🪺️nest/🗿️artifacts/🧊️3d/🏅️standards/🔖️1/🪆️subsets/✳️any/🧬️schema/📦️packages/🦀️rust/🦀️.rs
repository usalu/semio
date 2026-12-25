//! 🧬️ Schema crate of `s.nest.nest3d`: document, delta, mutations and codecs.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

#[path = "."]
pub mod schema {
    #[path = "../../🦀️.rs"]
    mod component;
    pub use component::*;

    #[path = "../../📸️snapshot/🦀️.rs"]
    pub mod snapshot;
    #[path = "../../🔺️diff/🦀️.rs"]
    pub mod diff;

}

pub use schema::diff;

#[path = "."]
pub mod io {
    #[path = "."]
    pub mod text {
        #[path = "../../../🚪️io/📝️text/📸️snapshot/🦀️.rs"]
        pub mod snapshot;
        #[path = "../../../🚪️io/📝️text/🔺️diff/🦀️.rs"]
        pub mod diff;
    }
    #[path = "."]
    pub mod binary {
        #[path = "../../../🚪️io/💾️binary/📸️snapshot/🦀️.rs"]
        pub mod snapshot;
        #[path = "../../../🚪️io/💾️binary/🔺️diff/🦀️.rs"]
        pub mod diff;
    }
    #[path = "../../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs"]
    pub mod sqlite;
}

pub use schema::snapshot::Nest3dSnapshot;
