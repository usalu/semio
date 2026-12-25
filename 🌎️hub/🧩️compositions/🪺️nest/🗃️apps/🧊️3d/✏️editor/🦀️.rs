//! 🪺️ Mounted app dispatch for the Nest 3d editor.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_s_artifact_nest_3d::editor::nest3d::Nest3dEditor;

/// 🧩️ The Nest 3d editor and its retained member authority.
pub type Nest3dEditorApp = VcsArtifactApp<EditorApp<Nest3dEditor>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🧭️ Dispatch for the Nest 3d editor.
    pub enum Nest3dEditorApps: PluginApp {
        Editor(Nest3dEditorApp),
    }
}
