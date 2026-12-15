//! 🧩️ Owns the Grid3d editor mounted app dispatch.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

/// 🔐️ The Grid3d editor and its retained member authority.
pub type Grid3dEditorApp = VcsArtifactApp<EditorApp<semio_s_artifact_wfc_grid3d::editor::grid3d::Grid3dEditor>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗂️ Dispatch for the Grid3d editor.
    pub enum Grid3dEditorApps: PluginApp {
        Editor(Grid3dEditorApp),
    }
}
