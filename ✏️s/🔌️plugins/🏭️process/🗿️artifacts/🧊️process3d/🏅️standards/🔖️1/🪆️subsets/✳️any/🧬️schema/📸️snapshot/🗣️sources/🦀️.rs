//! 🗣️ Published Process3D snapshot schema text. The Rust snapshot records remain owned by their model packages.

pub const TYPESCRIPT: &str = include_str!("../🟦️.ts");
pub const GRAPHQL: &str = include_str!("../🔗️.graphql");
pub const JSON_SCHEMA: &str = include_str!("../🔣️.json");
pub const PROTO: &str = include_str!("../🛰️.proto");
pub use process3d_snapshot_sql::SQLITE;
