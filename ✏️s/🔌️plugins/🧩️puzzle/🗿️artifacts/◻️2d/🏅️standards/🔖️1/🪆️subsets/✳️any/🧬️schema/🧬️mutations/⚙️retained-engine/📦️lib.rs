//! 🧳️ Funded Puzzle 2D mutation preparation and selection.
#![allow(clippy::result_large_err)]
extern crate semio_os_kernel as protocol;

pub use semio_s_artifact_puzzle_2d_snapshot::standards::v1::subsets::any::schema::snapshot::Puzzle2dSnapshot;

pub mod standards { pub mod v1 { pub mod subsets { pub mod any { pub mod schema {
    pub use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::records;
    pub use semio_s_artifact_puzzle_2d_snapshot::standards::v1::subsets::any::schema::snapshot;
    pub use semio_s_artifact_puzzle_2d_schema::standards::v1::subsets::any::schema::{diff,puzzle2d_handle_rim,puzzle2d_points_distance};
}}}}}

#[path = "⚙️generic-core.rs"]
mod retained;
pub use retained::*;
