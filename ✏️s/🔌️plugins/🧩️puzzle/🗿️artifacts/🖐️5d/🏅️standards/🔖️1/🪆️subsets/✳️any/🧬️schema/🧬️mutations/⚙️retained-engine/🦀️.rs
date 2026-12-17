//! 🧳️ The shared Puzzle5d retained engine, generic over the mutation type.
#![allow(clippy::result_large_err)]
extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_os_kernel as vcs;
extern crate semio_framework_value_derive as value_derive;

pub use crate::standards::v1::subsets::any::schema::snapshot::Puzzle5dSnapshot;

#[path = "."]
pub mod standards{#[path = "."]pub mod v1{#[path = "."]pub mod subsets{#[path = "."]pub mod any{#[path = "."]pub mod schema{
    pub use semio_s_artifact_puzzle_5d_document_records::standards::v1::subsets::any::schema::document_records;
    pub use semio_s_artifact_puzzle_5d_snapshot::standards::v1::subsets::any::schema::snapshot;
    pub use semio_s_artifact_puzzle_5d_diff::standards::v1::subsets::any::schema::diff;
    pub use semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::kind_catalogs;
    #[path = "."]
    pub mod mutations{
        #[path = "../🔀️splice-scene-rows/🦀️.rs"]
        pub mod splice_scene_rows;
        #[path = "../🔀️splice-scene-row-batch/🦀️.rs"]
        pub mod splice_scene_row_batch;
        pub use semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::mutations::support;
        pub use splice_scene_rows::SpliceSceneRows;
    }
}}}}}

#[path = "🧱️core/🦀️.rs"]
mod retained;
pub use retained::*;
