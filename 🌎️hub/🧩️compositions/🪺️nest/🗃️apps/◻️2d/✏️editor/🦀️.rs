//! 🪺️ Mounted app dispatch for the Nest 2d editor.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_s_artifact_nest_2d::editor::nest2d::Nest2dEditor;

/// 🧩️ The Nest 2d editor and its retained member authority.
pub type Nest2dEditorApp = VcsArtifactApp<EditorApp<Nest2dEditor>>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🧭️ Dispatch for the Nest 2d editor.
    pub enum Nest2dEditorApps: PluginApp {
        Editor(Nest2dEditorApp),
    }
}
