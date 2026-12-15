//! 🧩️ Owns the Bitmap editor mounted app dispatch.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

/// 🔐️ The Bitmap editor and its retained member authority.
pub type BitmapEditorApp = VcsArtifactApp<EditorApp<semio_s_artifact_wfc_bitmap::editor::bitmap::BitmapEditor>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗂️ Dispatch for the Bitmap editor.
    pub enum BitmapEditorApps: PluginApp {
        Editor(BitmapEditorApp),
    }
}
