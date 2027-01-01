//! 🧬️ schema of `semio-s-artifact-stdio-semio-brep` — a path-preserving carve of the artifact root mounts.

#![allow(async_fn_in_trait)]

extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;


#[path = "."]
pub mod schema {
    #[path = "../../🦀️.rs"]
    mod component;
    pub use component::*;
    #[path = "."]
    pub mod snapshot {
        pub use semio_s_artifact_stdio_semio_brep_snapshot::schema::snapshot::*;
        #[path = "../../📸️snapshot/🔁️body/🦀️.rs"]
        pub mod body;
        #[cfg(test)]
        #[path = "../../📸️snapshot/🧪️tests/🔬️unit/🦀️.rs"]
        pub mod tests;
    }
    #[path = "../../📦️canonical-source/🦀️.rs"]
    pub mod canonical_source;
}

#[cfg(feature = "owned-receiving")]
pub use semio_s_artifact_stdio_semio_brep_snapshot::original_receiving::OriginalBrepReceiving;

#[path = "../../📦️carrier/🦀️.rs"]
pub mod carrier;

#[cfg(any(test, feature = "testkit"))]
#[path = "../../🧪️testkit/🦀️.rs"]
pub mod testkit;
