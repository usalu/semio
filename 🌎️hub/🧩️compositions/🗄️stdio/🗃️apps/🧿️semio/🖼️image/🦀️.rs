//! 🏛️ Mounted app dispatch published from artifact-owned Stdio contributions.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🎛️ Mounted app dispatch for this artifact dialect.
    pub enum StdioSemioImageApps: PluginApp {
        SemioImageEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_semio_image::editor::SemioImageEditor>>),
        SemioImageViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_semio_image::viewer::SemioImageViewer>>),
    }
}
