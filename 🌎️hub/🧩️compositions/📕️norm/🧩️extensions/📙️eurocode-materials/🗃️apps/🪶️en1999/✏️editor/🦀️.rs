//! ✏️ The En1999 editor app of the `norm-eurocode-materials` plugin: the one instantiation of the instance runtime for [`semio_s_artifact_norm_en1999_editor::En1999PlayApp`], compiled here once so the plugin crate only delegates to it.

#![allow(async_fn_in_trait)]
#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::PluginApp;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app of the En1999 editor.
    pub enum En1999EditorApp: PluginApp {
        App(VcsArtifactApp<EditorApp<semio_s_artifact_norm_en1999_editor::En1999PlayApp>>),
    }
}
