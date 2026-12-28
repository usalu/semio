//! 📕️ Prototype-only XLSX composition for the existing Stdio Office runtime identity.

use semio_hub_stdio_xlsx_apps::StdioXlsxApps;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::{ExecutionMode, Plugin, PluginAssemblyError};

/// 🔌️ Builds the XLSX contribution using its existing mounted registrations.
pub fn plugin() -> Result<Plugin<StdioXlsxApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioXlsxApps>::new("stdio-office")
        .label(semio_plugin::LocalizedLabel::native("Stdio Spreadsheets", "Stdio-Tabellen"))
        .version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-office")
        .schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS)
        .depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_xlsx::assembly()?.into_runtime()?);
    let native_factories = semio_s_artifact_stdio_xlsx::native_codecs().into_iter().filter(|factory| factory.id == "stdio.native.xlsx.v1");
    for kind in semio_hub_stdio_catalog_projection::native_codec_kind_specs(native_factories)? {
        builder = builder.artifact_kind(kind);
    }
    builder = builder.contributes_topic(semio_hub_stdio_catalog_projection::hosted_artifact_catalog_contribution_for(
        "stdio-office",
        "semio:stdio-office",
        &[semio_s_artifact_stdio_xlsx::contribution()],
    )?);
    builder = builder.registered::<semio_hub_stdio_xlsx_registration::XlsxEditorCreate>(semio_hub_stdio_xlsx_registration::xlsx_editor_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_registration::XlsxViewerCreate>(semio_hub_stdio_xlsx_registration::xlsx_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_registration::XlsxStrictEditorCreate>(semio_hub_stdio_xlsx_registration::xlsx_strict_editor_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_registration::XlsxStrictViewerCreate>(semio_hub_stdio_xlsx_registration::xlsx_strict_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_registration::XlsxTransitionalEditorCreate>(semio_hub_stdio_xlsx_registration::xlsx_transitional_editor_registration());
    builder = builder.registered::<semio_hub_stdio_xlsx_registration::XlsxTransitionalViewerCreate>(semio_hub_stdio_xlsx_registration::xlsx_transitional_viewer_registration());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_xlsx::artifact_kind().id });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    let mut plugin = builder.try_build()?;
    plugin.manifest.tags = vec!["stdio".into(), "spreadsheets".into()];
    Ok(plugin)
}

semio_plugin::plugin_exports!(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, plugin, StdioXlsxApps);

#[cfg(test)]
mod tests {
    #[test]
    fn scoped_component_retains_the_workbook_contract() {
        let manifest = super::plugin().unwrap().manifest;
        let mut rows = vec![format!("plugin {}", manifest.plugin_id)];
        rows.extend(manifest.apps.iter().map(|app| format!("app {}", app.id)));
        rows.extend(manifest.hosted_artifact_kinds.iter().map(|kind| format!("host {} {} {}", kind.id, kind.schema, kind.owner)));
        rows.extend(manifest.artifact_kinds.iter().map(|kind| format!("kind {}", kind.id)));
        rows.extend(manifest.topic_contributions.iter().map(|topic| format!("topic {}", topic.topic)));
        rows.sort();
        assert_eq!(rows.join("\n") + "\n", include_str!("🧪️tests/contract.txt"));
    }
}
