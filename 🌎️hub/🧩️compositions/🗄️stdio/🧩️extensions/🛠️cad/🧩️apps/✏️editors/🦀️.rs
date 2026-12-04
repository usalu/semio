//! 🏛️ Mounted app dispatch published from artifact-owned Stdio contributions.

#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🎛️ Mounted app dispatch for this artifact dialect.
    pub enum StdioCadEditorApps: PluginApp {
        StepAnyEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_step_base_editor::editor::step_any::StepAnyEditor>>),
        StepCc1Editor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_step_cc1_editor::editor::step_cc1::StepCc1Editor>>),
        StepCc2Editor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_step_cc2_editor::editor::step_cc2::StepCc2Editor>>),
        StepCc3Editor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_step_cc3_editor::editor::step_cc3::StepCc3Editor>>),
        StepCc4Editor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_step_cc4_editor::editor::step_cc4::StepCc4Editor>>),
        StepCc5Editor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_step_cc5_editor::editor::step_cc5::StepCc5Editor>>),
        StepCc6Editor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_step_cc6_editor::editor::step_cc6::StepCc6Editor>>),
        DxfAnyEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_dxf::editor::dxf::DxfAnyEditor>>),
        DwgAc1018Editor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_dwg_editor_ac1018::editor::dwg_ac1018::DwgAc1018Editor>>),
        DwgAc1024Editor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_dwg_editor::editor::dwg_ac1024::DwgAc1024Editor>>),
    }
}
