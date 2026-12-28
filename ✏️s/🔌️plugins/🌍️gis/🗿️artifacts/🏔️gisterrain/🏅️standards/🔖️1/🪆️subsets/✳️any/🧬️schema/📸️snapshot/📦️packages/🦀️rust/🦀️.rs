//! 📸️ Terrain snapshot model and its native persistence.

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

pub use schema::snapshot::GisTerrainSnapshot;
pub mod schema {
    pub use super::standards::v1::subsets::any::schema::*;
}
pub use schema::imported_map::artifact_items::{GISTERRAIN_DIALECT, GIS_3D_TERRAIN_SCHEMA};
pub use schema::imported_map::artifact_items_3::{
    gis_terrain_elevation_grid, gis_terrain_mesh_buffers, gis_terrain_mesh_child_handle,
    gis_terrain_mesh_content_key, gis_terrain_mesh_from_snapshot, TerrainElevationGrid, TerrainTileMeshJson,
};
#[path = "../../../💡️inferences/📐️elevation-edit/🦀️.rs"]
pub mod elevation_edit;
#[path = "../../../💡️inferences/📤️media-export/📐️scene/🦀️.rs"]
pub mod terrain_scene_export;

#[path = "."]
pub mod standards {
    #[path = "."]
    pub mod v1 {
        #[path = "."]
        pub mod subsets {
            #[path = "."]
            pub mod any {
                #[path = "."]
                pub mod schema {
                    pub use semio_s_artifact_gis_gisterrain_terrain_descriptor::standards::v1::subsets::any::schema::terrain_descriptor;
                    #[path = "../../../🗺️imported-map/🦀️.rs"]
                    pub mod imported_map;
                    #[path = "."]
                    pub mod snapshot {
                        #[path = "../../🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod text {
                        #[path = "../../../../🚪️io/📝️text/📸️snapshot/🦀️.rs"]
                        pub mod snapshot;
                        #[path = "../../../../🚪️io/📝️text/🌍️geojson/🦀️.rs"]
                        pub mod geojson;
                    }
                    #[path = "."]
                    pub mod sqlite {
                        #[path = "../../../../🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs"]
                        pub mod snapshot;
                    }
                    #[path = "."]
                    pub mod binary {
                        #[path = "."]
                        pub mod snapshot {
                            #[path = "../../../../🚪️io/💾️binary/📸️snapshot/📦️pack/🦀️.rs"]
                            pub mod owned_pack;
                        }
                    }
                }
            }
        }
    }
}
