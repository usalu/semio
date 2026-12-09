//! 🏛️ Mounted app dispatch published from artifact-owned Stdio contributions.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🎛️ Mounted app dispatch for this artifact dialect.
    pub enum StdioTiffApps: PluginApp {
        TiffAnyEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_tiff::editor::tiff_any::TiffAnyEditor>>),
        TiffAnyViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_tiff::viewer::tiff_any::TiffAnyViewer>>),
        TiffBaselineEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_tiff::editor::tiff_baseline::TiffBaselineEditor>>),
        TiffBaselineViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_tiff::viewer::tiff_baseline::TiffBaselineViewer>>),
    }
}
