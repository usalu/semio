//! ✏️ `s.fem.fem2d` play app editor: the app, its manifest, view commands, options and the edit mode.

#![allow(clippy::result_large_err)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_os_kernel as vcs;

#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod fem2d {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;
        #[path = "."]
        pub mod examples {
            #[path = "."]
            pub mod demo_session {
                #[path = "../../📚️examples/🎬️demo-session/🦀️.rs"]
                mod component;
                pub use component::*;
                #[cfg(test)]
                #[path = "../../📚️examples/🎬️demo-session/🧪️tests/🧩️example/🦀️.rs"]
                mod tests;
            }
        }
        #[cfg(test)]
        #[path = "../../🌉️wasm/🧪️tests/🔬️unit/🦀️.rs"]
        mod wasm;
        #[path = "."]
        pub mod commands {
            pub use semio_s_artifact_fem_2d_editor_result_commands::editor::fem2d::commands::{result_animation_tick, set_result_animation, set_result_display};
            #[path = "../../🎮️commands/🎥️set-camera/🦀️.rs"]
            pub mod set_camera;
            #[path = "../../🎮️commands/🎚️reset-window-settings/🦀️.rs"]
            pub mod reset_window_settings;
            #[path = "../../🎮️commands/🤝️commit-canvas-boundary/🦀️.rs"]
            pub mod commit_canvas_boundary;
            #[path = "../../🎮️commands/🖱️canvas-pointer-down/🦀️.rs"]
            pub mod canvas_pointer_down;
            #[path = "../../🎮️commands/🖱️canvas-pointer-move/🦀️.rs"]
            pub mod canvas_pointer_move;
            #[path = "../../🎮️commands/🖱️canvas-pointer-up/🦀️.rs"]
            pub mod canvas_pointer_up;
            #[path = "../../🎮️commands/🎯️focus-entity/🦀️.rs"]
            pub mod focus_entity;
            #[path = "../../🎮️commands/🧭️gumball/🦀️.rs"]
            pub mod gumball;
        }
        #[path = "."]
        pub mod options {
            #[path = "../../🛠️options/🔄️transform/🦀️.rs"]
            pub mod transform;
        }
        #[path = "../../🛠️window-measures/🦀️.rs"]
        pub mod window_measures;
        #[path = "."]
        pub mod modes {
            #[path = "."]
            pub mod edit {
                #[path = "../../🎭️modes/✏️edit/🦀️.rs"]
                mod component;
                pub use component::*;
            }
        }
    }
}
