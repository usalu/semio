//! 🗃️ The closed runtime app fleet of the generation3d viewer surface: one crate per app so the app machinery of the composition is never instantiated in a single compilation unit.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The one-app fleet of the generation3d viewer surface, routed by the composition's own fleet enum.
    pub enum Generation3dViewerApps: PluginApp {
        Generation3dViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_procedural_3d_viewer::Generation3dViewer>>),
    }
}
