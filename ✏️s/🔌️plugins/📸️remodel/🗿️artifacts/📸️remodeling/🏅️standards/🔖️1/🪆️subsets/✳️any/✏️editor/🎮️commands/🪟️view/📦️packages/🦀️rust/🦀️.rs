//! 👁️ remodeling view commands: model view, cameras, picked faces, alignment, mesh-edit settings and mesh file export.

extern crate semio_os_kernel as store;

#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod remodeling {
        #[path = "."]
        pub mod commands {
            #[path = "../../../🎚️set-export-option/🦀️.rs"]
            pub mod set_export_option;
            #[path = "../../../📐️align/🦀️.rs"]
            pub mod align;
            #[path = "../../../📦️export-mesh-file/🦀️.rs"]
            pub mod export_mesh_file;
            #[path = "../../../🔺️face-selection/🦀️.rs"]
            pub mod face_selection;
            #[path = "../../../🔺️face-pointer/🦀️.rs"]
            pub mod face_pointer;
            #[path = "../../../✂️set-mesh-edit/🦀️.rs"]
            pub mod set_mesh_edit;
            #[path = "../../../🔎️set-inspection/🦀️.rs"]
            pub mod set_inspection;
            #[path = "../../../🎨️set-display-mode/🦀️.rs"]
            pub mod set_display_mode;
            #[path = "../../../🖱️pick-camera/🦀️.rs"]
            pub mod pick_camera;
            #[path = "../../../⬅️previous-camera/🦀️.rs"]
            pub mod previous_camera;
            #[path = "../../../➡️next-camera/🦀️.rs"]
            pub mod next_camera;
            #[path = "../../../👁️view-camera/🦀️.rs"]
            pub mod view_camera;
            #[path = "../../../📷️set-camera/🦀️.rs"]
            pub mod set_camera;
            #[path = "../../../👓️set-layer-visibility/🦀️.rs"]
            pub mod set_layer_visibility;
        }
    }
}
