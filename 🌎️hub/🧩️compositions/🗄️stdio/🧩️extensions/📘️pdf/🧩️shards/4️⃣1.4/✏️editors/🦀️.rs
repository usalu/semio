//! 🏛️ Mounted app dispatch published from artifact-owned Stdio contributions.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🎛️ Mounted app dispatch for this artifact dialect.
    pub enum StdioPdf14EditorApps: PluginApp {
        Pdf14AEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf14a::Pdf14AEditor>>),
        Pdf14Editor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf14::Pdf14Editor>>),
        Pdf14XEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pdf::editor::pdf14x::Pdf14XEditor>>),
    }
}
