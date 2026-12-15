//! 🧩️ Owns the Grid2d viewer mounted app dispatch.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

/// 🔐️ The Grid2d viewer and its retained member authority.
pub type Grid2dViewerApp = VcsArtifactApp<ViewerApp<semio_s_artifact_wfc_grid2d::viewer::grid2d::Grid2dViewer>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗂️ Dispatch for the Grid2d viewer.
    pub enum Grid2dViewerApps: PluginApp {
        Viewer(Grid2dViewerApp),
    }
}
