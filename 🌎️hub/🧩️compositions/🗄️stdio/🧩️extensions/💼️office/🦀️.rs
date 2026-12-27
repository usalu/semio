//! 🧩️ Typed runtime assembly published from artifact-owned composition contributions.

#![recursion_limit = "512"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The present owner-authored runtime app contributions.
    pub enum StdioOfficeApps: PluginApp {
        StdioCsvEditorApps(semio_hub_stdio_csv_editor_apps::StdioCsvEditorApps),
        StdioCsvViewerApps(semio_hub_stdio_csv_viewer_apps::StdioCsvViewerApps),
        StdioTsvEditorApps(semio_hub_stdio_tsv_editor_apps::StdioTsvEditorApps),
        StdioTsvViewerApps(semio_hub_stdio_tsv_viewer_apps::StdioTsvViewerApps),
        StdioXlsxApps(semio_hub_stdio_xlsx_apps::StdioXlsxApps),
    }
}

/// 🔌️ Builds the exact present artifact and app contributions.
pub fn plugin() -> Result<Plugin<StdioOfficeApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioOfficeApps>::new("stdio-office").label(semio_plugin::LocalizedLabel::native("Stdio Spreadsheets", "Stdio-Tabellen")).version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-office").schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_csv::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_xlsx::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_tsv::assembly()?.into_runtime()?);
    let mut native_factories = Vec::new();
    native_factories.extend(semio_s_artifact_stdio_csv::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.csv.v1")));
    native_factories.extend(semio_s_artifact_stdio_xlsx::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.xlsx.v1")));
    native_factories.extend(semio_s_artifact_stdio_tsv::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.tsv.v1")));
    for kind in semio_hub_stdio_catalog_projection::native_codec_kind_specs(native_factories)? { builder = builder.artifact_kind(kind); }
    builder = builder.contributes_topic(semio_hub_stdio_catalog_projection::hosted_artifact_catalog_contribution_for("stdio-office", "semio:stdio-office", &[semio_s_artifact_stdio_csv::contribution(), semio_s_artifact_stdio_xlsx::contribution(), semio_s_artifact_stdio_tsv::contribution()])?);
    builder = builder.registered::<semio_hub_stdio_csv_editor_registration::CsvEditorCreate>(semio_hub_stdio_csv_editor_registration::csv_editor_registration());
    builder = builder.registered::<semio_hub_stdio_csv_viewer_registration::CsvViewerCreate>(semio_hub_stdio_csv_viewer_registration::csv_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_tsv_editor_registration::TsvEditorCreate>(semio_hub_stdio_tsv_editor_registration::tsv_editor_registration());
    builder = builder.registered::<semio_hub_stdio_tsv_viewer_registration::TsvViewerCreate>(semio_hub_stdio_tsv_viewer_registration::tsv_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_registration::XlsxEditorCreate>(semio_hub_stdio_xlsx_registration::xlsx_editor_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_registration::XlsxViewerCreate>(semio_hub_stdio_xlsx_registration::xlsx_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_registration::XlsxStrictEditorCreate>(semio_hub_stdio_xlsx_registration::xlsx_strict_editor_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_registration::XlsxStrictViewerCreate>(semio_hub_stdio_xlsx_registration::xlsx_strict_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_registration::XlsxTransitionalEditorCreate>(semio_hub_stdio_xlsx_registration::xlsx_transitional_editor_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_registration::XlsxTransitionalViewerCreate>(semio_hub_stdio_xlsx_registration::xlsx_transitional_viewer_registration());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_csv::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_xlsx::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_tsv::definition()?.identity().as_str().into() });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    let mut plugin = builder.try_build()?;
    plugin.manifest.tags = vec!["stdio".into(), "spreadsheets".into()];
    Ok(plugin)
}
