//! 🖼️ Terrain editor panels and example presentation.

pub use semio_s_artifact_gis_gisterrain_inferences::{standards, GisTerrainSnapshot};
pub mod schema {
    pub use semio_s_artifact_gis_gisterrain_inferences::schema::*;
}
pub mod editor {
    pub mod gis3d {
        pub const GIS3D_PLAY_APP_ID: &str = "gis3d-play";
    }
}

#[path = "🗿️artifact/🦀️.rs"]
pub mod artifact_panel;
#[path = "🔍️terrain-data/🦀️.rs"]
pub mod terrain_data;
#[path = "../../📚️examples/🎬️demo/🦀️.rs"]
pub mod demo;
#[path = "../../📚️examples/🏞️alpine-valley/🦀️.rs"]
pub mod alpine_valley;
#[path = "../../📚️examples/🌋️volcano-crater/🦀️.rs"]
pub mod volcano_crater;
pub mod examples {
    pub use crate::{alpine_valley, demo, volcano_crater};
}
