//! 🧩️ Owns the Grid3d viewer mounted app dispatch.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

/// 🔐️ The Grid3d viewer and its retained member authority.
pub type Grid3dViewerApp = VcsArtifactApp<ViewerApp<semio_s_artifact_wfc_grid3d::viewer::grid3d::Grid3dViewer>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗂️ Dispatch for the Grid3d viewer.
    pub enum Grid3dViewerApps: PluginApp {
        Viewer(Grid3dViewerApp),
    }
}
