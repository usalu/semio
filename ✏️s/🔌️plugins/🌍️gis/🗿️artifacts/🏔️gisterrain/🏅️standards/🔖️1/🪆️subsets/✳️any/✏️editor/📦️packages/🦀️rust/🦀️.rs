//! ✏️ editor of `semio-s-artifact-gis-gisterrain` — a path-preserving carve of the artifact root mounts.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

pub use crate::schema::snapshot::GisTerrainSnapshot;
pub mod schema {
    pub use super::standards::v1::subsets::any::schema::*;
}
pub use semio_s_artifact_gis_gisterrain_inferences::{GISTERRAIN_DIALECT, GIS_3D_TERRAIN_SCHEMA};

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
                    pub use semio_s_artifact_gis_gisterrain_schema::standards::v1::subsets::any::schema::*;
                    pub use semio_s_artifact_gis_gisterrain_terrain_descriptor::standards::v1::subsets::any::schema::terrain_descriptor;
                    pub use semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::schema::imported_map;
                    pub use semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::schema::snapshot;
                    #[path = "."]
                    pub mod mutations {
                        pub use semio_s_artifact_gis_gisterrain_operations::standards::v1::subsets::any::schema::mutations::*;
                    }
                }
                #[path = "."]
                pub mod io {
                    #[path = "."]
                    pub mod text {
                        pub use semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::io::text::snapshot;
                    }
                }
            }
        }
    }
}
pub use semio_s_artifact_gis_gisterrain_operations::mutations;
pub use semio_s_artifact_gis_gisterrain_editor_presentation::examples;
#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod gis3d {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;
        pub use semio_s_artifact_gis_gisterrain_editor_presentation::artifact_panel;
        pub use semio_s_artifact_gis_gisterrain_editor_presentation::terrain_data;
        #[path = "."]
        pub mod presence {
            pub use semio_s_artifact_gis_gisterrain_terrain_descriptor::editor::gis3d::presence::*;
        }
        #[path = "."]
        pub mod commands {
            #[path = "../../🎮️commands/📉️contours/🦀️.rs"]
            pub mod contours;
            #[path = "../../🎮️commands/📏️grade-region/🦀️.rs"]
            pub mod grade_region;
            #[path = "../../🎮️commands/📐️edit-elevation/🦀️.rs"]
            pub mod edit_elevation;
            #[path = "../../🎮️commands/🏔️elevation-source/🦀️.rs"]
            pub mod elevation_source;
            #[path = "../../🎮️commands/🎨️example/🦀️.rs"]
            pub mod example;
            #[path = "../../🎮️commands/🏔️exaggeration/🦀️.rs"]
            pub mod exaggeration;
            #[path = "../../🎮️commands/📥️import-elevation/🦀️.rs"]
            pub mod import_elevation;
            #[path = "../../🎮️commands/🌍️geojson/🦀️.rs"]
            pub mod geojson;
            #[path = "../../🎮️commands/📤️media/🦀️.rs"]
            pub mod media;
            #[path = "../../🎮️commands/📂️local-file/🦀️.rs"]
            pub(crate) mod local_file;
            #[path = "."]
            pub mod overlays {
                pub use semio_s_artifact_gis_gisterrain_overlay_commands::*;
            }
            #[path = "../../🎮️commands/👁️view/🦀️.rs"]
            pub mod view;
        }
        #[path = "."]
        pub mod modes {
            #[path = "."]
            pub mod view {
                pub use semio_s_artifact_gis_gisterrain_relocated_engine_tests::editor::gis3d::modes::view::*;
                #[path = "."]
                pub mod windows {
                    pub use semio_s_artifact_gis_gisterrain_relocated_engine_tests::editor::gis3d::modes::view::windows::*;
                    #[path = "."]
                    pub mod terrain {
                        pub use semio_s_artifact_gis_gisterrain_relocated_engine_tests::editor::gis3d::modes::view::windows::terrain::*;
                        #[path = "."]
                        pub mod config {
                            pub use semio_s_artifact_gis_gisterrain_relocated_engine_tests::editor::gis3d::modes::view::windows::terrain::config::*;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod presentation_integration {
    #[test]
    fn tab_is_first_in_the_workbench_group_of_the_manifest() {
        let declaration = crate::editor::gis3d::create_gis3d_app();
        let first = declaration.panel_tabs.iter().find(|tab| matches!(tab.group, semio_plugin::PanelGroup::Workbench)).expect("a workbench tab");
        assert_eq!(first.body_key.as_deref(), Some(crate::editor::gis3d::artifact_panel::BODY_ARTIFACT));
    }
}
