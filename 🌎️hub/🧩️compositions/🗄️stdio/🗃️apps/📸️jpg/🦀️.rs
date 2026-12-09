//! 🏛️ Mounted app dispatch published from artifact-owned Stdio contributions.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🎛️ Mounted app dispatch for this artifact dialect.
    pub enum StdioJpgApps: PluginApp {
        JpgAnyEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_jpg::editor::jpg_any::JpgAnyEditor>>),
        JpgAnyViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_jpg::viewer::jpg_any::JpgAnyViewer>>),
        JpgBaselineEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_jpg::editor::jpg_baseline::JpgBaselineEditor>>),
        JpgBaselineViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_jpg::viewer::jpg_baseline::JpgBaselineViewer>>),
    }
}
