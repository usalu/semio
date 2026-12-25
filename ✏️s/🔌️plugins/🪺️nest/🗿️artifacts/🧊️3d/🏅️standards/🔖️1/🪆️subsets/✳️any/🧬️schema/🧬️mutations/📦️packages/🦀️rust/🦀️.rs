//! 🧬️ `semio-s-artifact-nest-3d-mut-any`: the mutation enum, document-wide mutations and op codecs.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

pub use semio_s_artifact_nest_3d_schema::{diff, Nest3dSnapshot};
pub use schema::mutations::Nest3dMutation;

#[path = "."]
pub mod schema {
    pub use semio_s_artifact_nest_3d_schema::schema::*;

    #[path = "."]
    pub mod mutations {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;
        pub use semio_s_artifact_nest_3d_mut_inventory::schema::mutations::*;
        #[path = "."]
        pub mod change_rules {
            #[path = "../../📐️change-rules/🦀️.rs"]
            mod component;
            pub use component::*;
            #[path = "../../📐️change-rules/🔺️diff/🦀️.rs"]
            mod diff;
            #[path = "../../📐️change-rules/↩️inverse/🦀️.rs"]
            mod inverse;
        }
        #[path = "."]
        pub mod replace_content {
            #[path = "../../🔁️replace-content/🦀️.rs"]
            mod component;
            pub use component::*;
            #[path = "../../🔁️replace-content/🔺️diff/🦀️.rs"]
            mod diff;
            #[path = "../../🔁️replace-content/↩️inverse/🦀️.rs"]
            mod inverse;
        }
    }
}

#[path = "."]
pub mod io {
    pub use semio_s_artifact_nest_3d_schema::io::sqlite;
    #[path = "."]
    pub mod text {
        pub use semio_s_artifact_nest_3d_schema::io::text::{diff, snapshot};
        #[path = "../../../../🚪️io/📝️text/🧬️mutations/🦀️.rs"]
        pub mod mutations;
    }
    #[path = "."]
    pub mod binary {
        pub use semio_s_artifact_nest_3d_schema::io::binary::{diff, snapshot};
        #[path = "../../../../🚪️io/💾️binary/🧬️mutations/🦀️.rs"]
        pub mod mutations;
    }
}

#[cfg(test)]
#[path = "../../../../🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
