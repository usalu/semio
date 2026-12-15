//! 🀄️ Mounted app dispatch for the WFC 2d viewer.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_s_artifact_wfc_2d::viewer::wfc2d::Wfc2dViewer;

/// 🧩️ The WFC 2d viewer and its retained member authority.
pub type Wfc2dViewerApp = VcsArtifactApp<ViewerApp<Wfc2dViewer>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🧭️ Dispatch for the WFC 2d viewer.
    pub enum Wfc2dViewerApps: PluginApp {
        Viewer(Wfc2dViewerApp),
    }
}
