//! 🧩️ Owns the Grid2d editor mounted app dispatch.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

/// 🔐️ The Grid2d editor and its retained member authority.
pub type Grid2dEditorApp = VcsArtifactApp<EditorApp<semio_s_artifact_wfc_grid2d::editor::grid2d::Grid2dEditor>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗂️ Dispatch for the Grid2d editor.
    pub enum Grid2dEditorApps: PluginApp {
        Editor(Grid2dEditorApp),
    }
}
