//! 🏛️ Mounted app dispatch published from artifact-owned Stdio contributions.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🎛️ Mounted app dispatch for this artifact dialect.
    pub enum StdioDocxApps: PluginApp {
        DocxEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_docx_base::editor::docx::standards::v_ecma_376::subsets::base::DocxEditor>>),
        DocxViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_docx_base::viewer::docx::standards::v_ecma_376::subsets::base::DocxViewer>>),
        DocxStrictEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_docx_strict::editor::docx::standards::v_ecma_376::subsets::strict::DocxStrictEditor>>),
        DocxStrictViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_docx_strict::viewer::docx::standards::v_ecma_376::subsets::strict::DocxStrictViewer>>),
        DocxTransitionalEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_docx_transitional::editor::docx::standards::v_ecma_376::subsets::transitional::DocxTransitionalEditor>>),
        DocxTransitionalViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_docx_transitional::viewer::docx::standards::v_ecma_376::subsets::transitional::DocxTransitionalViewer>>),
    }
}
