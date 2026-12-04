//! 🧩️ Typed runtime assembly published from artifact-owned composition contributions.

#![recursion_limit = "512"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The present owner-authored runtime app contributions.
    pub enum StdioCadApps: PluginApp {
        StdioCadEditorApps(semio_hub_stdio_cad_editors::StdioCadEditorApps),
        StdioCadViewerApps(semio_hub_stdio_cad_viewers::StdioCadViewerApps),
    }
}

/// 🔌️ Builds the exact present artifact and app contributions.
pub fn plugin() -> Result<Plugin<StdioCadApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioCadApps>::new("stdio-cad").label(semio_plugin::LocalizedLabel::native("Stdio CAD", "Stdio CAD")).version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-cad").schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.host_artifact(semio_s_artifact_stdio_step::declaration(semio_s_artifact_stdio_step::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.host_artifact(semio_s_artifact_stdio_dwg::declaration(semio_s_artifact_stdio_dwg::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.host_artifact(semio_s_artifact_stdio_dxf::declaration(semio_s_artifact_stdio_dxf::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.registered::<semio_hub_stdio_cad_editors_registration::StepAnyEditorCreate>(semio_hub_stdio_cad_editors_registration::step_any_editor_registration());
    builder = builder.registered::<semio_hub_stdio_cad_viewers_registration::StepAnyViewerCreate>(semio_hub_stdio_cad_viewers_registration::step_any_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_cad_editors_registration::StepCc1EditorCreate>(semio_hub_stdio_cad_editors_registration::step_cc1_editor_registration());
    builder = builder.registered::<semio_hub_stdio_cad_viewers_registration::StepCc1ViewerCreate>(semio_hub_stdio_cad_viewers_registration::step_cc1_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_cad_editors_registration::StepCc2EditorCreate>(semio_hub_stdio_cad_editors_registration::step_cc2_editor_registration());
    builder = builder.registered::<semio_hub_stdio_cad_viewers_registration::StepCc2ViewerCreate>(semio_hub_stdio_cad_viewers_registration::step_cc2_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_cad_editors_registration::StepCc3EditorCreate>(semio_hub_stdio_cad_editors_registration::step_cc3_editor_registration());
    builder = builder.registered::<semio_hub_stdio_cad_viewers_registration::StepCc3ViewerCreate>(semio_hub_stdio_cad_viewers_registration::step_cc3_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_cad_editors_registration::StepCc4EditorCreate>(semio_hub_stdio_cad_editors_registration::step_cc4_editor_registration());
    builder = builder.registered::<semio_hub_stdio_cad_viewers_registration::StepCc4ViewerCreate>(semio_hub_stdio_cad_viewers_registration::step_cc4_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_cad_editors_registration::StepCc5EditorCreate>(semio_hub_stdio_cad_editors_registration::step_cc5_editor_registration());
    builder = builder.registered::<semio_hub_stdio_cad_viewers_registration::StepCc5ViewerCreate>(semio_hub_stdio_cad_viewers_registration::step_cc5_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_cad_editors_registration::StepCc6EditorCreate>(semio_hub_stdio_cad_editors_registration::step_cc6_editor_registration());
    builder = builder.registered::<semio_hub_stdio_cad_viewers_registration::StepCc6ViewerCreate>(semio_hub_stdio_cad_viewers_registration::step_cc6_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_cad_editors_registration::DxfAnyEditorCreate>(semio_hub_stdio_cad_editors_registration::dxf_any_editor_registration());
    builder = builder.registered::<semio_hub_stdio_cad_viewers_registration::DxfAnyViewerCreate>(semio_hub_stdio_cad_viewers_registration::dxf_any_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_cad_editors_registration::DwgAc1018EditorCreate>(semio_hub_stdio_cad_editors_registration::dwg_ac1018_editor_registration());
    builder = builder.registered::<semio_hub_stdio_cad_viewers_registration::DwgAc1018ViewerCreate>(semio_hub_stdio_cad_viewers_registration::dwg_ac1018_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_cad_editors_registration::DwgAc1024EditorCreate>(semio_hub_stdio_cad_editors_registration::dwg_ac1024_editor_registration());
    builder = builder.registered::<semio_hub_stdio_cad_viewers_registration::DwgAc1024ViewerCreate>(semio_hub_stdio_cad_viewers_registration::dwg_ac1024_viewer_registration());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_step::artifact_kind().id });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_dwg::artifact_kind().id });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_dxf::artifact_kind().id });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    builder.try_build()
}
