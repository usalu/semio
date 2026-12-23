//! 🎚️ The view commands and window options of the flow editor: they read no document content and publish no parent mutation.

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;

pub use semio_s_artifact_flow_flow_mutations::{FlowMutation, FlowSnapshot};

#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod flow {
        pub use semio_s_artifact_flow_flow_inferences::editor::flow::editor_vocabulary;
        pub use semio_s_artifact_flow_flow_inferences::editor::flow::terminology;
        #[path = "."]
        pub mod commands {
            #[path = "../../../🎮️commands/🖱️context-menu-at/🦀️.rs"]
            pub mod context_menu_at;
            #[path = "../../../🎮️commands/🎯️focus-selection/🦀️.rs"]
            pub mod focus_selection;
            #[path = "../../../🎮️commands/🔭️node-graph-viewport/🦀️.rs"]
            pub mod node_graph_viewport;
            #[path = "../../../🎮️commands/🔦️open-spotlight/🦀️.rs"]
            pub mod open_spotlight;
            #[path = "../../../🎮️commands/🖼️replace-image/🦀️.rs"]
            pub mod replace_image;
            #[path = "../../../🎮️commands/🛍️set-catalogue-sections/🦀️.rs"]
            pub mod set_catalogue_sections;
            #[path = "../../../🎮️commands/🪆️set-cluster-view/🦀️.rs"]
            pub mod set_cluster_view;
            #[path = "../../../🎮️commands/📏️set-grid-factor/🦀️.rs"]
            pub mod set_grid_factor;
            #[path = "../../../🎮️commands/🧲️set-grid-snap-enabled/🦀️.rs"]
            pub mod set_grid_snap_enabled;
            #[path = "../../../🎮️commands/👁️set-grid-visible/🦀️.rs"]
            pub mod set_grid_visible;
            #[path = "../../../🎮️commands/🔬️set-lod-mode/🦀️.rs"]
            pub mod set_lod_mode;
            #[path = "../../../🎮️commands/🧊️set-preview-mesh/🦀️.rs"]
            pub mod set_preview_mesh;
            #[path = "../../../🎮️commands/🙈️set-preview-off/🦀️.rs"]
            pub mod set_preview_off;
        }
        #[path = "."]
        pub mod modes {
            #[path = "."]
            pub mod edit {
                #[path = "."]
                pub mod windows {
                    #[path = "."]
                    pub mod main {
                        pub use semio_s_artifact_flow_flow_config::editor::flow::modes::edit::windows::main::config;
                        #[path = "."]
                        pub mod options {
                            #[path = "../../../🎭️modes/✏️edit/🪟️windows/🌊️main/☑️options/🌐️grid/🦀️.rs"]
                            pub mod grid;
                            #[path = "../../../🎭️modes/✏️edit/🪟️windows/🌊️main/☑️options/🔭️lod/🦀️.rs"]
                            pub mod lod;
                            #[path = "../../../🎭️modes/✏️edit/🪟️windows/🌊️main/☑️options/📏️proximity/🦀️.rs"]
                            pub mod proximity;
                        }
                    }
                }
            }
        }
    }
}
