//! 👁️ Owns the CAD viewer's mounted app dispatch: the one `VcsArtifactApp<ViewerApp<..>>` instantiation of the cad plugin, compiled in its own unit so the hub crate stays under the library compile-memory ceiling.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_s_artifact_cad_cad_viewer::CadViewer;
use semio_s_artifact_stdio_semio::SemioMembers;

/// 🔒️ The cad viewer and its retained member authority.
pub type CadViewerApp = VcsArtifactApp<ViewerApp<CadViewer>, SemioMembers>;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗂️ Dispatch for the cad viewer.
    pub enum CadViewerApps: PluginApp {
        Viewer(CadViewerApp),
    }
}
