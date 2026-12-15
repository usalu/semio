//! 🧩️ Owns the Bitmap viewer mounted app dispatch.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

/// 🔐️ The Bitmap viewer and its retained member authority.
pub type BitmapViewerApp = VcsArtifactApp<ViewerApp<semio_s_artifact_wfc_bitmap::viewer::bitmap::BitmapViewer>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗂️ Dispatch for the Bitmap viewer.
    pub enum BitmapViewerApps: PluginApp {
        Viewer(BitmapViewerApp),
    }
}
