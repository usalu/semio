//! 🪺️ Mounted app dispatch for the Nest 3d viewer.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
pub use semio_s_artifact_nest_3d::Nest3dViewerApp;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🧭️ Dispatch for the Nest 3d viewer.
    pub enum Nest3dViewerApps: PluginApp {
        Viewer(Nest3dViewerApp),
    }
}
