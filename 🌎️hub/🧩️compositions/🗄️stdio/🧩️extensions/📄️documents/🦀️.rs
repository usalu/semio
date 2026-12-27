//! 🧩️ Typed runtime assembly published from artifact-owned composition contributions.

#![recursion_limit = "512"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The present owner-authored runtime app contributions.
    pub enum StdioDocumentsApps: PluginApp {
        StdioDocxApps(semio_hub_stdio_docx_apps::StdioDocxApps),
        StdioPptxApps(semio_hub_stdio_pptx_apps::StdioPptxApps),
        StdioIdmlApps(semio_hub_stdio_idml_apps::StdioIdmlApps),
    }
}

/// 🔌️ Builds the exact present artifact and app contributions.
pub fn plugin() -> Result<Plugin<StdioDocumentsApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioDocumentsApps>::new("stdio-documents").label(semio_plugin::LocalizedLabel::native("Stdio Documents", "Stdio-Dokumente")).version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-documents").schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_docx::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_pptx::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_idml::assembly()?.into_runtime()?);
    let mut native_factories = Vec::new();
    native_factories.extend(semio_s_artifact_stdio_docx::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.docx.v1")));
    native_factories.extend(semio_s_artifact_stdio_pptx::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.pptx.v1")));
    native_factories.extend(semio_s_artifact_stdio_idml::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.idml.v1")));
    for kind in semio_hub_stdio_catalog_projection::native_codec_kind_specs(native_factories)? { builder = builder.artifact_kind(kind); }
    builder = builder.contributes_topic(semio_hub_stdio_catalog_projection::hosted_artifact_catalog_contribution_for("stdio-documents", "semio:stdio-documents", &[semio_s_artifact_stdio_docx::contribution(), semio_s_artifact_stdio_pptx::contribution(), semio_s_artifact_stdio_idml::contribution()])?);
    builder = builder.registered::<semio_hub_stdio_docx_registration::DocxEditorCreate>(semio_hub_stdio_docx_registration::docx_editor_registration());
    builder = builder.registered::<semio_hub_stdio_docx_registration::DocxViewerCreate>(semio_hub_stdio_docx_registration::docx_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_docx_registration::DocxStrictEditorCreate>(semio_hub_stdio_docx_registration::docx_strict_editor_registration());
    builder = builder.registered::<semio_hub_stdio_docx_registration::DocxStrictViewerCreate>(semio_hub_stdio_docx_registration::docx_strict_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_docx_registration::DocxTransitionalEditorCreate>(semio_hub_stdio_docx_registration::docx_transitional_editor_registration());
    builder = builder.registered::<semio_hub_stdio_docx_registration::DocxTransitionalViewerCreate>(semio_hub_stdio_docx_registration::docx_transitional_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_pptx_registration::PptxEditorCreate>(semio_hub_stdio_pptx_registration::pptx_editor_registration());
    builder = builder.registered::<semio_hub_stdio_pptx_registration::PptxViewerCreate>(semio_hub_stdio_pptx_registration::pptx_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_pptx_registration::PptxStrictEditorCreate>(semio_hub_stdio_pptx_registration::pptx_strict_editor_registration());
    builder = builder.registered::<semio_hub_stdio_pptx_registration::PptxStrictViewerCreate>(semio_hub_stdio_pptx_registration::pptx_strict_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_pptx_registration::PptxTransitionalEditorCreate>(semio_hub_stdio_pptx_registration::pptx_transitional_editor_registration());
    builder = builder.registered::<semio_hub_stdio_pptx_registration::PptxTransitionalViewerCreate>(semio_hub_stdio_pptx_registration::pptx_transitional_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_idml_registration::IdmlEditorCreate>(semio_hub_stdio_idml_registration::idml_editor_registration());
    builder = builder.registered::<semio_hub_stdio_idml_registration::IdmlViewerCreate>(semio_hub_stdio_idml_registration::idml_viewer_registration());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_docx::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_pptx::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_idml::definition()?.identity().as_str().into() });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    let mut plugin = builder.try_build()?;
    plugin.manifest.tags = vec!["stdio".into()];
    Ok(plugin)
}
