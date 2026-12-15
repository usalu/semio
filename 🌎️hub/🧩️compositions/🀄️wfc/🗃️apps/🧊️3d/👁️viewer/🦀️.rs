//! 🀄️ Mounted app dispatch for the WFC 3d viewer.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_s_artifact_wfc_3d::viewer::wfc3d::Wfc3dViewer;

/// 🧩️ The WFC 3d viewer and its retained member authority.
pub type Wfc3dViewerApp = VcsArtifactApp<ViewerApp<Wfc3dViewer>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🧭️ Dispatch for the WFC 3d viewer.
    pub enum Wfc3dViewerApps: PluginApp {
        Viewer(Wfc3dViewerApp),
    }
}
