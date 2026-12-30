//! 👁️ The Iso16757 viewer app of the `norm-product-data` plugin: the one instantiation of the instance runtime for [`semio_s_artifact_norm_iso16757_viewer::Iso16757Viewer`], compiled here once so the plugin crate only delegates to it.

#![allow(async_fn_in_trait)]
#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::PluginApp;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app of the Iso16757 viewer.
    pub enum Iso16757ViewerApp: PluginApp {
        App(VcsArtifactApp<ViewerApp<semio_s_artifact_norm_iso16757_viewer::Iso16757Viewer>>),
    }
}
