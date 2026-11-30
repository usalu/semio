//! ✏️ Owns the CAD editor's mounted app dispatch: the one `VcsArtifactApp<EditorApp<..>>` instantiation of the cad plugin, compiled in its own unit so the hub crate stays under the library compile-memory ceiling.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_s_artifact_cad_cad_editor::CadPlayApp;
use semio_s_artifact_stdio_semio::SemioMembers;

/// 🔐️ The cad editor and its retained member authority.
pub type CadEditorApp = VcsArtifactApp<EditorApp<CadPlayApp>, SemioMembers>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🧭️ Dispatch for the cad editor.
    pub enum CadEditorApps: PluginApp {
        Editor(CadEditorApp),
    }
}
