//! ✏️ Binary editor composition.

#![recursion_limit = "256"]
#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_value_derive as value_derive;

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

pub type BinaryEditorApp = VcsArtifactApp<EditorApp<editor::binary::BinaryEditor>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    pub enum BinaryEditorApps: PluginApp {
        Editor(BinaryEditorApp),
    }
}

pub use semio_s_artifact_stdio_binary_mutations::{schema, standards, BinaryMutation, BinarySnapshot, STDIO_BINARY_DOCUMENT_SCHEMA};

#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod binary {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;
        pub use semio_s_artifact_stdio_binary_snapshot::editor::binary::edit_rules;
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
