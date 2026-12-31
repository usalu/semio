//! 💡️ The inference types crate of `s.nest.nest2d`.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_os_kernel as vcs;

pub mod schema {
    pub use super::standards::v1::subsets::any::schema::*;
}
pub mod diff {
    pub use semio_s_artifact_nest_2d_diff::diff::*;
}

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod schema {
                pub use semio_s_artifact_nest_2d_schema::standards::v1::subsets::any::schema::snapshot;
                #[path = "."]
                pub mod inferences {
                #[path = "../../🦀️.rs"]
                mod component;
                pub use component::*;
                #[path = "../../🔄️conversion/🦀️.rs"]
                pub mod conversion;
                #[path = "../../📏️linear/🦀️.rs"]
                pub mod linear;
                #[path = "../../🧮️solve/🦀️.rs"]
                pub mod solve;
                }
                }
            }
        }
    }
}
