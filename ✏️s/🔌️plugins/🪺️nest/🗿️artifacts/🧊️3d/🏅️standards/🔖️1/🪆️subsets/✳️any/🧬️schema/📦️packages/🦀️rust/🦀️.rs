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

    pub use semio_s_artifact_nest_3d_snapshot::snapshot;
    #[path = "../../🔺️diff/🦀️.rs"]
    pub mod diff;

}

pub use schema::diff;

#[path = "."]
pub mod io {
    #[path = "."]
    pub mod text {
        pub use semio_s_artifact_nest_3d_snapshot::text_snapshot as snapshot;
        #[path = "../../../🚪️io/📝️text/🔺️diff/🦀️.rs"]
        pub mod diff;
    }
    #[path = "."]
    pub mod binary {
        pub use semio_s_artifact_nest_3d_snapshot::binary_snapshot as snapshot;
        #[path = "../../../🚪️io/💾️binary/🔺️diff/🦀️.rs"]
        pub mod diff;
    }
    pub use semio_s_artifact_nest_3d_snapshot::sqlite_snapshot as sqlite;
}

pub use schema::snapshot::Nest3dSnapshot;
