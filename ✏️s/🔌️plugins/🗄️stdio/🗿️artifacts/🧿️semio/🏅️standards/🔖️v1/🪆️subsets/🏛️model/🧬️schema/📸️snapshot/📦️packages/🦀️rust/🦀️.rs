//! 📸️ snapshot of `semio-s-artifact-stdio-semio-model` — a path-preserving carve of the artifact root mounts.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

#[path = "."]
pub mod io {
    #[path = "."]
    pub mod binary {
        #[path = "../../../../🚪️io/💾️binary/📸️snapshot/🦀️.rs"]
        pub mod snapshot;
    }
    #[path = "."]
    pub mod text {
        #[path = "../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs"]
        pub mod snapshot;
    }
    #[path = "."]
    pub mod sqlite {
        #[path = "../../../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs"]
        pub mod snapshot;
    }
}
#[path = "."]
pub mod schema {
    #[path = "."]
    pub mod snapshot {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;
    }
}
semio_s_artifact_stdio_semio_base::semio_snapshot_retirement!(schema::snapshot::SemioModelSnapshot);

#[cfg(all(test, feature = "owned-receiving-measurement"))]
#[test]
fn model_has_owned_record_receiving_for_measurement() {
    fn accepts<T: semio_framework_dsl_record::receiving::owned::DslOwnedReceivingRecord>() {}
    accepts::<schema::snapshot::SemioModelSnapshot>();
}

#[cfg(all(test, feature = "owned-receiving-measurement"))]
#[path = "../../🧪️tests/🫴️owned-measurement/🦀️.rs"]
mod owned_measurement;

#[cfg(all(test, feature = "owned-receiving-measurement"))]
#[path = "../../🧪️tests/🫴️owned-measurement/⚖️paired.rs"]
mod paired_measurement;
