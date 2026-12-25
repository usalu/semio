//! 🪺️ Mounted app dispatch for the Nest 2d viewer.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_s_artifact_nest_2d::viewer::nest2d::Nest2dViewer;

/// 🧩️ The Nest 2d viewer and its retained member authority.
pub type Nest2dViewerApp = VcsArtifactApp<ViewerApp<Nest2dViewer>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🧭️ Dispatch for the Nest 2d viewer.
    pub enum Nest2dViewerApps: PluginApp {
        Viewer(Nest2dViewerApp),
    }
}
