//! 🧩️ Typed runtime assembly published from artifact-owned composition contributions.

#![recursion_limit = "512"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The present owner-authored runtime app contributions.
    pub enum StdioSemioApps: PluginApp {
        StdioSemioBrepApps(semio_hub_stdio_semio_brep_apps::StdioSemioBrepApps),
        StdioSemioDrawingApps(semio_hub_stdio_semio_drawing_apps::StdioSemioDrawingApps),
        StdioSemioGraphApps(semio_hub_stdio_semio_graph_apps::StdioSemioGraphApps),
        StdioSemioKitApps(semio_hub_stdio_semio_kit_apps::StdioSemioKitApps),
        StdioSemioMeshApps(semio_hub_stdio_semio_mesh_apps::StdioSemioMeshApps),
        StdioSemioObjectApps(semio_hub_stdio_semio_object_apps::StdioSemioObjectApps),
        StdioSemioTableApps(semio_hub_stdio_semio_table_apps::StdioSemioTableApps),
        StdioSemioTextApps(semio_hub_stdio_semio_text_apps::StdioSemioTextApps),
        StdioSemioAnimationApps(semio_hub_stdio_semio_animation_apps::StdioSemioAnimationApps),
        StdioSemioAnyApps(semio_hub_stdio_semio_any_apps::StdioSemioAnyApps),
        StdioSemioAudioApps(semio_hub_stdio_semio_audio_apps::StdioSemioAudioApps),
        StdioSemioCadApps(semio_hub_stdio_semio_cad_apps::StdioSemioCadApps),
        StdioSemioDocumentApps(semio_hub_stdio_semio_document_apps::StdioSemioDocumentApps),
        StdioSemioFlowApps(semio_hub_stdio_semio_flow_apps::StdioSemioFlowApps),
        StdioSemioImageApps(semio_hub_stdio_semio_image_apps::StdioSemioImageApps),
        StdioSemioModelApps(semio_hub_stdio_semio_model_apps::StdioSemioModelApps),
        StdioSemioPresentationApps(semio_hub_stdio_semio_presentation_apps::StdioSemioPresentationApps),
        StdioSemioValueApps(semio_hub_stdio_semio_value_apps::StdioSemioValueApps),
        StdioSemioVideoApps(semio_hub_stdio_semio_video_apps::StdioSemioVideoApps),
    }
}

/// 🔌️ Builds the exact present artifact and app contributions.
pub fn plugin() -> Result<Plugin<StdioSemioApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioSemioApps>::new("stdio-semio").label(semio_plugin::LocalizedLabel::native("Stdio Semio", "Stdio Semio")).version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-semio").schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_semio_catalog::assembly()?.into_runtime()?);
    builder = builder.contributes_topic(semio_hub_stdio_catalog_projection::hosted_artifact_catalog_contribution_for("stdio-semio", "semio:stdio-semio", &[semio_s_artifact_stdio_semio_catalog::contribution()])?);
    builder = builder.registered::<semio_hub_stdio_semio_brep_registration::SemioBrepEditorCreate>(semio_hub_stdio_semio_brep_registration::semio_brep_editor_registration());
    builder = builder.editor_mutation_roster::<semio_s_artifact_stdio_semio_brep::editor::SemioBrepEditor>();
    builder = builder.registered::<semio_hub_stdio_semio_brep_registration::SemioBrepViewerCreate>(semio_hub_stdio_semio_brep_registration::semio_brep_viewer_registration());
    builder = builder.viewer_mutation_roster::<semio_s_artifact_stdio_semio_brep::viewer::SemioBrepViewer>();
    builder = builder.registered::<semio_hub_stdio_semio_drawing_registration::SemioDrawingEditorCreate>(semio_hub_stdio_semio_drawing_registration::semio_drawing_editor_registration());
    builder = builder.editor_mutation_roster::<semio_s_artifact_stdio_semio_drawing::editor::SemioDrawingEditor>();
    builder = builder.registered::<semio_hub_stdio_semio_drawing_registration::SemioDrawingViewerCreate>(semio_hub_stdio_semio_drawing_registration::semio_drawing_viewer_registration());
    builder = builder.viewer_mutation_roster::<semio_s_artifact_stdio_semio_drawing::viewer::SemioDrawingViewer>();
    builder = builder.registered::<semio_hub_stdio_semio_graph_registration::SemioGraphEditorCreate>(semio_hub_stdio_semio_graph_registration::semio_graph_editor_registration());
    builder = builder.editor_mutation_roster::<semio_s_artifact_stdio_semio_graph::editor::SemioGraphEditor>();
    builder = builder.registered::<semio_hub_stdio_semio_graph_registration::SemioGraphViewerCreate>(semio_hub_stdio_semio_graph_registration::semio_graph_viewer_registration());
    builder = builder.viewer_mutation_roster::<semio_s_artifact_stdio_semio_graph::viewer::SemioGraphViewer>();
    builder = builder.registered::<semio_hub_stdio_semio_kit_registration::SemioKitEditorCreate>(semio_hub_stdio_semio_kit_registration::semio_kit_editor_registration());
    builder = builder.editor_mutation_roster::<semio_s_artifact_stdio_semio_kit::editor::SemioKitEditor>();
    builder = builder.registered::<semio_hub_stdio_semio_kit_registration::SemioKitViewerCreate>(semio_hub_stdio_semio_kit_registration::semio_kit_viewer_registration());
    builder = builder.viewer_mutation_roster::<semio_s_artifact_stdio_semio_kit::viewer::SemioKitViewer>();
    builder = builder.registered::<semio_hub_stdio_semio_mesh_registration::SemioMeshEditorCreate>(semio_hub_stdio_semio_mesh_registration::semio_mesh_editor_registration());
    builder = builder.editor_mutation_roster::<semio_s_artifact_stdio_semio_mesh::editor::SemioMeshEditor>();
    builder = builder.registered::<semio_hub_stdio_semio_mesh_registration::SemioMeshViewerCreate>(semio_hub_stdio_semio_mesh_registration::semio_mesh_viewer_registration());
    builder = builder.viewer_mutation_roster::<semio_s_artifact_stdio_semio_mesh::viewer::SemioMeshViewer>();
    builder = builder.registered::<semio_hub_stdio_semio_object_registration::SemioObjectEditorCreate>(semio_hub_stdio_semio_object_registration::semio_object_editor_registration());
    builder = builder.editor_mutation_roster::<semio_s_artifact_stdio_semio_object::editor::SemioObjectEditor>();
    builder = builder.registered::<semio_hub_stdio_semio_object_registration::SemioObjectViewerCreate>(semio_hub_stdio_semio_object_registration::semio_object_viewer_registration());
    builder = builder.viewer_mutation_roster::<semio_s_artifact_stdio_semio_object::viewer::SemioObjectViewer>();
    builder = builder.registered::<semio_hub_stdio_semio_table_registration::SemioTableEditorCreate>(semio_hub_stdio_semio_table_registration::semio_table_editor_registration());
    builder = builder.editor_mutation_roster::<semio_s_artifact_stdio_semio_table::editor::SemioTableEditor>();
    builder = builder.registered::<semio_hub_stdio_semio_table_registration::SemioTableViewerCreate>(semio_hub_stdio_semio_table_registration::semio_table_viewer_registration());
    builder = builder.viewer_mutation_roster::<semio_s_artifact_stdio_semio_table::viewer::SemioTableViewer>();
    builder = builder.registered::<semio_hub_stdio_semio_text_registration::SemioTextEditorCreate>(semio_hub_stdio_semio_text_registration::semio_text_editor_registration());
    builder = builder.editor_mutation_roster::<semio_s_artifact_stdio_semio_text::editor::SemioTextEditor>();
    builder = builder.registered::<semio_hub_stdio_semio_text_registration::SemioTextViewerCreate>(semio_hub_stdio_semio_text_registration::semio_text_viewer_registration());
    builder = builder.viewer_mutation_roster::<semio_s_artifact_stdio_semio_text::viewer::SemioTextViewer>();
    builder = builder.registered::<semio_hub_stdio_semio_animation_registration::SemioAnimationEditorCreate>(semio_hub_stdio_semio_animation_registration::semio_animation_editor_registration());
    builder = builder.registered::<semio_hub_stdio_semio_animation_registration::SemioAnimationViewerCreate>(semio_hub_stdio_semio_animation_registration::semio_animation_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_semio_any_registration::SemioAnyEditorCreate>(semio_hub_stdio_semio_any_registration::semio_any_editor_registration());
    builder = builder.registered::<semio_hub_stdio_semio_any_registration::SemioAnyViewerCreate>(semio_hub_stdio_semio_any_registration::semio_any_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_semio_audio_registration::SemioAudioEditorCreate>(semio_hub_stdio_semio_audio_registration::semio_audio_editor_registration());
    builder = builder.registered::<semio_hub_stdio_semio_audio_registration::SemioAudioViewerCreate>(semio_hub_stdio_semio_audio_registration::semio_audio_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_semio_cad_registration::SemioCadEditorCreate>(semio_hub_stdio_semio_cad_registration::semio_cad_editor_registration());
    builder = builder.registered::<semio_hub_stdio_semio_cad_registration::SemioCadViewerCreate>(semio_hub_stdio_semio_cad_registration::semio_cad_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_semio_document_registration::SemioDocumentEditorCreate>(semio_hub_stdio_semio_document_registration::semio_document_editor_registration());
    builder = builder.registered::<semio_hub_stdio_semio_document_registration::SemioDocumentViewerCreate>(semio_hub_stdio_semio_document_registration::semio_document_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_semio_flow_registration::SemioFlowEditorCreate>(semio_hub_stdio_semio_flow_registration::semio_flow_editor_registration());
    builder = builder.registered::<semio_hub_stdio_semio_flow_registration::SemioFlowViewerCreate>(semio_hub_stdio_semio_flow_registration::semio_flow_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_semio_image_registration::SemioImageEditorCreate>(semio_hub_stdio_semio_image_registration::semio_image_editor_registration());
    builder = builder.registered::<semio_hub_stdio_semio_image_registration::SemioImageViewerCreate>(semio_hub_stdio_semio_image_registration::semio_image_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_semio_model_registration::SemioModelEditorCreate>(semio_hub_stdio_semio_model_registration::semio_model_editor_registration());
    builder = builder.registered::<semio_hub_stdio_semio_model_registration::SemioModelViewerCreate>(semio_hub_stdio_semio_model_registration::semio_model_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_semio_presentation_registration::SemioPresentationEditorCreate>(semio_hub_stdio_semio_presentation_registration::semio_presentation_editor_registration());
    builder = builder.registered::<semio_hub_stdio_semio_presentation_registration::SemioPresentationViewerCreate>(semio_hub_stdio_semio_presentation_registration::semio_presentation_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_semio_value_registration::SemioValueEditorCreate>(semio_hub_stdio_semio_value_registration::semio_value_editor_registration());
    builder = builder.registered::<semio_hub_stdio_semio_value_registration::SemioValueViewerCreate>(semio_hub_stdio_semio_value_registration::semio_value_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_semio_video_registration::SemioVideoEditorCreate>(semio_hub_stdio_semio_video_registration::semio_video_editor_registration());
    builder = builder.registered::<semio_hub_stdio_semio_video_registration::SemioVideoViewerCreate>(semio_hub_stdio_semio_video_registration::semio_video_viewer_registration());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_semio::definition()?.identity().as_str().into() });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    let mut plugin = builder.try_build()?;
    plugin.manifest.tags = vec!["stdio".into(), "semio-artifacts".into()];
    Ok(plugin)
}
