//! 🪺️ Mounted app dispatch for the Nest 3d viewer.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_s_artifact_nest_3d::viewer::nest3d::Nest3dViewer;

/// 🧩️ The Nest 3d viewer and its retained member authority.
pub type Nest3dViewerApp = VcsArtifactApp<ViewerApp<Nest3dViewer>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🧭️ Dispatch for the Nest 3d viewer.
    pub enum Nest3dViewerApps: PluginApp {
        Viewer(Nest3dViewerApp),
    }
}
