//! 🧬️ Bounded Block 5D geometry catalog import.
extern crate semio_os_kernel as store;
#[cfg(test)]
extern crate semio_os_kernel as protocol;
#[cfg(test)]
pub use semio_s_artifact_puzzle_5d_snapshot::Puzzle5dSnapshot;
pub use semio_s_artifact_puzzle_5d_mut_any_8::editor::puzzle5d::entities::PUZZLE5D_IMPORT_SEMANTIC_ITEMS;
pub mod standards { pub mod v1 { pub mod subsets { pub mod any { pub mod schema {
pub use semio_s_artifact_puzzle_5d_document_records::standards::v1::subsets::any::schema::document_records;
pub use semio_s_artifact_puzzle_5d_mut_any_5::standards::v1::subsets::any::schema::mutations;
} } } } }
#[path = "../../🦀️.rs"]
pub mod geometry;
