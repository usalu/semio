//! 📌️ Presentation components and examples for the GIS terrain editor.

pub use semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::schema::snapshot::GisTerrainSnapshot;

#[path = "🗿️artifact/🦀️.rs"]
pub mod artifact_panel;
#[path = "🔍️terrain-data/🦀️.rs"]
pub mod terrain_data;

#[path = "../../📚️examples"]
pub mod examples {
    #[path = "🏞️alpine-valley/🦀️.rs"]
    pub mod alpine_valley;
    #[path = "🎬️demo/🦀️.rs"]
    pub mod demo;
    #[path = "🌋️volcano-crater/🦀️.rs"]
    pub mod volcano_crater;
}

mod standards {
    pub mod v1 {
        pub mod subsets {
            pub mod any {
                pub mod io {
                    pub mod text {
                        pub use semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::io::text::snapshot;
                    }
                }
            }
        }
    }
}

pub mod editor {
    pub mod gis3d {
        pub const GIS3D_PLAY_APP_ID: &str = "gis3d-play";
    }
}

#[cfg(test)]
mod schema {
    pub use semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::schema::imported_map;
}
