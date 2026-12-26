//! ✏️ `stdio.dwg` editors, viewers and examples of both standards.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_value_derive as value_derive;

#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod dwg_ac1024 {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;
        #[path = "../../🧭️edit-rules/🦀️.rs"]
        pub mod edit_rules;
        #[path = "../../🎮️commands/🦀️.rs"]
        pub mod commands;
        pub use semio_s_artifact_stdio_dwg_editor_support::input;
        pub use semio_s_artifact_stdio_dwg_editor_support::shapes;
        pub use semio_s_artifact_stdio_dwg_editor_support::command_line;
        #[path = "../../👻️preview/🦀️.rs"]
        pub mod preview;
        pub use semio_s_artifact_stdio_dwg_editor_support::session;
        #[path = "../../🫧️transient/🦀️.rs"]
        pub mod transient;
        #[path = "../../🏷️labels/🦀️.rs"]
        pub mod labels;
        #[path = "../../🕹️interaction/🦀️.rs"]
        pub mod interaction;
        pub use semio_s_artifact_stdio_dwg_editor_export as export;
        #[path = "../../📌️panels/🦀️.rs"]
        pub mod panels;
        #[path = "../../📋️clipboard/🦀️.rs"]
        pub mod clipboard;
        #[path = "."]
        pub mod presence {
            #[path = "../../👥️presence/🧬️schema/🦀️.rs"]
            pub mod schema;
        }
        #[path = "."]
        pub mod config {
            #[path = "../../🎚️config/🧬️schema/🦀️.rs"]
            pub mod schema;
        }
        #[path = "."]
        pub mod modes {
            #[path = "."]
            pub mod edit {
                #[path = "../../🎭️modes/✏️edit/🦀️.rs"]
                mod component;
                pub use component::*;
                #[path = "."]
                pub mod windows {
                    #[path = "."]
                    pub mod main {
                        #[path = "../../🎭️modes/✏️edit/🪟️windows/🪟️main/🦀️.rs"]
                        mod component;
                        pub use component::*;
                    }
                }
            }
        }
    }
}
pub use semio_s_artifact_stdio_dwg_viewer::viewer;
