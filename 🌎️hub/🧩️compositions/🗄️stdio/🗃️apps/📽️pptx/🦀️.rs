//! 🏛️ Mounted app dispatch published from artifact-owned Stdio contributions.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🎛️ Mounted app dispatch for this artifact dialect.
    pub enum StdioPptxApps: PluginApp {
        PptxEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pptx_base::editor::pptx::standards::v_ecma_376::subsets::base::PptxEditor>>),
        PptxViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pptx_base::viewer::pptx::standards::v_ecma_376::subsets::base::PptxViewer>>),
        PptxStrictEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pptx_strict::editor::pptx::standards::v_ecma_376::subsets::strict::PptxStrictEditor>>),
        PptxStrictViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pptx_strict::viewer::pptx::standards::v_ecma_376::subsets::strict::PptxStrictViewer>>),
        PptxTransitionalEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_pptx_transitional::editor::pptx::standards::v_ecma_376::subsets::transitional::PptxTransitionalEditor>>),
        PptxTransitionalViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pptx_transitional::viewer::pptx::standards::v_ecma_376::subsets::transitional::PptxTransitionalViewer>>),
    }
}
