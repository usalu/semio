//! 🧰️ remodeling editor kit: shared editor plumbing, window transient state and terminology.

extern crate semio_os_kernel as store;

#[path = "."]
pub mod examples {
    #[path = "."]
    pub mod app_remodeling_demo_session {
        #[path = "../../../📚️examples/🎬️demo-session/🦀️.rs"]
        mod component;
        pub use component::*;
        #[cfg(test)]
        #[path = "../../../📚️examples/🎬️demo-session/🧪️tests/🧩️example/🦀️.rs"]
        mod tests;
    }
}
#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod remodeling {
        #[path = "../../../📚️examples/🦀️.rs"]
        pub mod examples;
        #[path = "../../../🗣️terminology/🦀️.rs"]
        pub mod terminology;
        #[path = "../../🦀️.rs"]
        pub mod kit;
        #[path = "../../📐️alignment/🦀️.rs"]
        pub mod alignment;
        #[path = "../../🧭️align-edits/🦀️.rs"]
        pub mod align_edits;
        #[path = "../../✂️mesh-edit/🦀️.rs"]
        pub mod mesh_edit;
        #[path = "../../✂️mesh-edit-run/🦀️.rs"]
        pub mod mesh_edit_run;
        #[path = "../../🔺️face-selection/🦀️.rs"]
        pub mod face_selection;
        #[path = "../../🧭️guidance/🦀️.rs"]
        pub mod guidance;
        #[path = "../../🔭️lens-estimates/🦀️.rs"]
        pub mod lens_estimates;
        #[path = "../../🛤️motion-paths/🦀️.rs"]
        pub mod motion_paths;
        #[path = "../../🎚️params/🦀️.rs"]
        pub mod params;
    }
}
