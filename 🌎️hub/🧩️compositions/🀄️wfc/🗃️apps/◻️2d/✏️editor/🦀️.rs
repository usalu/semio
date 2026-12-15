//! 🀄️ Mounted app dispatch for the WFC 2d editor.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_s_artifact_wfc_2d::editor::wfc2d::Wfc2dEditor;

/// 🧩️ The WFC 2d editor and its retained member authority.
pub type Wfc2dEditorApp = VcsArtifactApp<EditorApp<Wfc2dEditor>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🧭️ Dispatch for the WFC 2d editor.
    pub enum Wfc2dEditorApps: PluginApp {
        Editor(Wfc2dEditorApp),
    }
}
