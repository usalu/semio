//! 🀄️ Mounted app dispatch for the WFC 3d editor.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_s_artifact_wfc_3d::editor::wfc3d::Wfc3dEditor;

/// 🧩️ The WFC 3d editor and its retained member authority.
pub type Wfc3dEditorApp = VcsArtifactApp<EditorApp<Wfc3dEditor>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🧭️ Dispatch for the WFC 3d editor.
    pub enum Wfc3dEditorApps: PluginApp {
        Editor(Wfc3dEditorApp),
    }
}
