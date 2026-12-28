//! 🗺️ Feature editing commands and spherical geometry of the GIS map editor.

pub use semio_s_artifact_gis_gismap_snapshot::standards::v1::subsets::any::schema::{feature::MapFeature, snapshot::GisMapSnapshot};

pub mod mutations {
    pub use semio_s_artifact_gis_gismap_mutations::standards::v1::subsets::any::schema::mutations::*;
    pub use semio_s_artifact_gis_gismap_mut_family::standards::v1::subsets::any::schema::mutations::{create_position, create_route, delete_position, delete_route, replace_position_data, replace_region_data, replace_route_data};
    pub use semio_s_artifact_gis_gismap_mut_any::standards::v1::subsets::any::schema::mutations::{create_region, delete_region, remove_position_property, remove_region_property, remove_route_property, set_position_property, set_region_property, set_route_property};
}

pub mod standards {
    pub mod v1 { pub mod subsets { pub mod any {
        pub mod schema { pub mod mutations { pub use semio_s_artifact_gis_gismap_mutations::standards::v1::subsets::any::schema::mutations::GisMapMutation; } }
        pub mod io { pub mod text { pub use semio_s_artifact_gis_gismap_snapshot::standards::v1::subsets::any::io::text::snapshot; } }
    } } }
}

pub mod tile_coordinates { pub use semio_s_artifact_gis_gismap_tile_coordinates::tile_coordinates::gis_policy; }
pub mod editor { pub mod gis2d { pub use crate::geometry; } }

#[path = "../../../../📐️geometry/🦀️.rs"]
pub mod geometry;
#[path = "../../🦀️.rs"]
pub mod features;
#[path = "../../../🎨️attributes/🦀️.rs"]
pub mod attributes;
