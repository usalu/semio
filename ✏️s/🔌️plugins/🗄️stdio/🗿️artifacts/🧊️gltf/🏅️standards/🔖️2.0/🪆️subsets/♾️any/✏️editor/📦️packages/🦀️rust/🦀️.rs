//! ✏️ `stdio.gltf` editor, re-exporting its viewer and examples.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_value_derive as value_derive;

pub use semio_s_artifact_stdio_gltf_examples::examples;
#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod gltf {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;
        #[path = "../../🎮️commands/🦀️.rs"]
        pub mod commands;
        #[path = "."]
        pub mod panels {
            #[path = "../../📌️panels/🔍️inspection/🦀️.rs"]
            pub mod inspection;
        }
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
pub use semio_s_artifact_stdio_gltf_viewer::viewer;
