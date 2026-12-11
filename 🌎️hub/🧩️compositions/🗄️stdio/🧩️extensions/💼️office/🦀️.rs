//! 🧩️ Typed runtime assembly published from artifact-owned composition contributions.

#![recursion_limit = "512"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The present owner-authored runtime app contributions.
    pub enum StdioOfficeApps: PluginApp {
        StdioDocxApps(semio_hub_stdio_docx_apps::StdioDocxApps),
        StdioPptxApps(semio_hub_stdio_pptx_apps::StdioPptxApps),
        StdioXlsxBaseEditorApps(semio_hub_stdio_xlsx_base_editor_apps::StdioXlsxBaseEditorApps),
        StdioXlsxBaseViewerApps(semio_hub_stdio_xlsx_base_viewer_apps::StdioXlsxBaseViewerApps),
        StdioXlsxStrictEditorApps(semio_hub_stdio_xlsx_strict_editor_apps::StdioXlsxStrictEditorApps),
        StdioXlsxStrictViewerApps(semio_hub_stdio_xlsx_strict_viewer_apps::StdioXlsxStrictViewerApps),
        StdioXlsxTransitionalEditorApps(semio_hub_stdio_xlsx_transitional_editor_apps::StdioXlsxTransitionalEditorApps),
        StdioXlsxTransitionalViewerApps(semio_hub_stdio_xlsx_transitional_viewer_apps::StdioXlsxTransitionalViewerApps),
        StdioIdmlApps(semio_hub_stdio_idml_apps::StdioIdmlApps),
    }
}

/// 🔌️ Builds the exact present artifact and app contributions.
pub fn plugin() -> Result<Plugin<StdioOfficeApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioOfficeApps>::new("stdio-office").label(semio_plugin::LocalizedLabel::native("Stdio Office", "Stdio Büro")).version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-office").schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.host_artifact(semio_s_artifact_stdio_docx::declaration(semio_s_artifact_stdio_docx::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.host_artifact(semio_s_artifact_stdio_pptx::declaration(semio_s_artifact_stdio_pptx::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.host_artifact(semio_s_artifact_stdio_xlsx::declaration(semio_s_artifact_stdio_xlsx::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.host_artifact(semio_s_artifact_stdio_idml::declaration(semio_s_artifact_stdio_idml::definition()?).map_err(PluginAssemblyError::definition)?);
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
    builder = builder.registered::<semio_hub_stdio_xlsx_base_editor_registration::XlsxEditorCreate>(semio_hub_stdio_xlsx_base_editor_registration::xlsx_editor_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_base_viewer_registration::XlsxViewerCreate>(semio_hub_stdio_xlsx_base_viewer_registration::xlsx_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_strict_editor_registration::XlsxStrictEditorCreate>(semio_hub_stdio_xlsx_strict_editor_registration::xlsx_strict_editor_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_strict_viewer_registration::XlsxStrictViewerCreate>(semio_hub_stdio_xlsx_strict_viewer_registration::xlsx_strict_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_transitional_editor_registration::XlsxTransitionalEditorCreate>(semio_hub_stdio_xlsx_transitional_editor_registration::xlsx_transitional_editor_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_transitional_viewer_registration::XlsxTransitionalViewerCreate>(semio_hub_stdio_xlsx_transitional_viewer_registration::xlsx_transitional_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_idml_registration::IdmlEditorCreate>(semio_hub_stdio_idml_registration::idml_editor_registration());
    builder = builder.registered::<semio_hub_stdio_idml_registration::IdmlViewerCreate>(semio_hub_stdio_idml_registration::idml_viewer_registration());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_docx::artifact_kind().id });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_pptx::artifact_kind().id });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_xlsx::artifact_kind().id });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_idml::artifact_kind().id });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    builder.try_build()
}
