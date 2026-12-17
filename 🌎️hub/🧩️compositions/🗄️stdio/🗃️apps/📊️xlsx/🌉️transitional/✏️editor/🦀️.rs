//! 🏛️ Mounted app dispatch published from artifact-owned Stdio contributions.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🎛️ Mounted app dispatch for this artifact dialect.
    pub enum StdioXlsxTransitionalEditorApps: PluginApp {
        XlsxTransitionalEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::XlsxTransitionalEditor>>),
    }
}
