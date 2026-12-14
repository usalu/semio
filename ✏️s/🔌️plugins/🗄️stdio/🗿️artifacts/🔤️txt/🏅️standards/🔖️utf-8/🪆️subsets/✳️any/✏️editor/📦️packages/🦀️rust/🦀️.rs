//! 🧩️ TXT editor surface and its owned runtime dispatch.

#![recursion_limit = "256"]
#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_value_derive as value_derive;

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

pub use semio_s_artifact_stdio_txt_mutations::schema;
pub use schema::mutations::TxtMutation;
pub use schema::snapshot::TxtSnapshot;
pub use semio_s_artifact_stdio_txt_schema::{artifact_kind, STDIO_TXT_DOCUMENT_SCHEMA};
pub use semio_s_artifact_stdio_txt_examples::examples;

pub type TxtEditorApp = VcsArtifactApp<EditorApp<editor::txt::TxtEditor>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    pub enum TxtEditorApps: PluginApp {
        Editor(TxtEditorApp),
    }
}

#[path = "."]
pub mod editor {
    #[path = "."]
    pub mod txt {
        #[path = "../../🦀️.rs"]
        mod component;
        pub use component::*;
        pub use semio_s_artifact_stdio_txt_examples::editor::txt::edit_rules;
        #[path = "."]
        pub mod modes {
            #[path = "."]
            pub mod edit {
                pub use semio_s_artifact_stdio_txt_inferences::editor::txt::modes::edit::*;
                pub use semio_s_artifact_stdio_txt_inferences::editor::txt::modes::edit::windows;
            }
        }
    }
}
