//! 🏛️ Mounted app dispatch published from artifact-owned Stdio contributions.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🎛️ Mounted app dispatch for this artifact dialect.
    pub enum StdioPdf14ViewerApps: PluginApp {
        Pdf14AViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf14a::Pdf14AViewer>>),
        Pdf14Viewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf14::Pdf14Viewer>>),
        Pdf14XViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_pdf::viewer::pdf14x::Pdf14XViewer>>),
    }
}
