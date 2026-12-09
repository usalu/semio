//! 🏛️ Mounted app dispatch published from artifact-owned Stdio contributions.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🎛️ Mounted app dispatch for this artifact dialect.
    pub enum StdioSemioKitApps: PluginApp {
        SemioKitEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_semio_kit::editor::SemioKitEditor>>),
        SemioKitViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_semio_kit::viewer::SemioKitViewer>>),
    }
}
