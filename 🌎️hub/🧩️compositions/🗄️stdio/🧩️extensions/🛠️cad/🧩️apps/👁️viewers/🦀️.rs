//! 🏛️ Mounted app dispatch published from artifact-owned Stdio contributions.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🎛️ Mounted app dispatch for this artifact dialect.
    pub enum StdioCadViewerApps: PluginApp {
        StepAnyViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_step_base_editor::viewer::step_any::StepAnyViewer>>),
        StepCc1Viewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_step_cc1_editor::viewer::step_cc1::StepCc1Viewer>>),
        StepCc2Viewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_step_cc2_editor::viewer::step_cc2::StepCc2Viewer>>),
        StepCc3Viewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_step_cc3_editor::viewer::step_cc3::StepCc3Viewer>>),
        StepCc4Viewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_step_cc4_editor::viewer::step_cc4::StepCc4Viewer>>),
        StepCc5Viewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_step_cc5_editor::viewer::step_cc5::StepCc5Viewer>>),
        StepCc6Viewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_step_cc6_editor::viewer::step_cc6::StepCc6Viewer>>),
        DxfAnyViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_dxf::viewer::dxf::DxfAnyViewer>>),
        DwgAc1018Viewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_dwg_editor_ac1018::viewer::dwg_ac1018::DwgAc1018Viewer>>),
        DwgAc1024Viewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_dwg_editor::viewer::dwg_ac1024::DwgAc1024Viewer>>),
    }
}
