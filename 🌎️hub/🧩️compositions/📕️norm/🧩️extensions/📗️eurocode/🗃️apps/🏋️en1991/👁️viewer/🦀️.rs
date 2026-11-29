//! 👁️ The En1991 viewer app of the `norm-eurocode` plugin: the one instantiation of the instance runtime for [`semio_s_artifact_norm_en1991_viewer::En1991Viewer`], compiled here once so the plugin crate only delegates to it.

#![allow(async_fn_in_trait)]
#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::PluginApp;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app of the En1991 viewer.
    pub enum En1991ViewerApp: PluginApp {
        App(VcsArtifactApp<ViewerApp<semio_s_artifact_norm_en1991_viewer::En1991Viewer>>),
    }
}
