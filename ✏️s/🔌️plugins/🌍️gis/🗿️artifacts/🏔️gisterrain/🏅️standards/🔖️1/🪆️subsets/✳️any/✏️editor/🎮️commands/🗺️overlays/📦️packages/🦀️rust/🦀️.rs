//! 🗺️ Terrain overlay commands and their localized validation.

pub use semio_s_artifact_gis_gisterrain_inferences::{schema, GisTerrainSnapshot};
pub use semio_s_artifact_gis_gisterrain_operations::mutations;
#[path = "../../🦀️.rs"]
mod commands;
pub use commands::*;
