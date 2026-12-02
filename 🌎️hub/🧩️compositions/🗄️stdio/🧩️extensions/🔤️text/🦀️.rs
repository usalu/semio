//! 🧩️ Typed runtime assembly published from artifact-owned composition contributions.

#![recursion_limit = "512"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The present owner-authored runtime app contributions.
    pub enum StdioTextApps: PluginApp {
        StdioTextEditorApps(semio_hub_stdio_txt_editor_apps::StdioTextEditorApps),
        StdioTextViewerApps(semio_hub_stdio_txt_viewer_apps::StdioTextViewerApps),
        StdioXmlEditorApps(semio_hub_stdio_xml_any_editor_apps::StdioXmlEditorApps),
        StdioXmlViewerApps(semio_hub_stdio_xml_any_viewer_apps::StdioXmlViewerApps),
        StdioValidXmlEditorApps(semio_hub_stdio_xml_valid_editor_apps::StdioValidXmlEditorApps),
        StdioValidXmlViewerApps(semio_hub_stdio_xml_valid_viewer_apps::StdioValidXmlViewerApps),
        StdioJsonEditorApps(semio_hub_stdio_json_any_editor_apps::StdioJsonEditorApps),
        StdioJsonViewerApps(semio_hub_stdio_json_any_viewer_apps::StdioJsonViewerApps),
        StdioIJsonEditorApps(semio_hub_stdio_json_i_json_editor_apps::StdioIJsonEditorApps),
        StdioIJsonViewerApps(semio_hub_stdio_json_i_json_viewer_apps::StdioIJsonViewerApps),
        StdioCsvEditorApps(semio_hub_stdio_csv_editor_apps::StdioCsvEditorApps),
        StdioCsvViewerApps(semio_hub_stdio_csv_viewer_apps::StdioCsvViewerApps),
        StdioTsvEditorApps(semio_hub_stdio_tsv_editor_apps::StdioTsvEditorApps),
        StdioTsvViewerApps(semio_hub_stdio_tsv_viewer_apps::StdioTsvViewerApps),
        StdioHtmlEditorApps(semio_hub_stdio_html_editor_apps::StdioHtmlEditorApps),
        StdioHtmlViewerApps(semio_hub_stdio_html_viewer_apps::StdioHtmlViewerApps),
    }
}

/// 🔌️ Builds the exact present artifact and app contributions.
pub fn plugin() -> Result<Plugin<StdioTextApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioTextApps>::new("stdio-text").label(semio_plugin::LocalizedLabel::native("Stdio Text", "Stdio Text")).version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-text").schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.host_artifact(semio_s_artifact_stdio_txt::declaration(semio_s_artifact_stdio_txt::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.host_artifact(semio_s_artifact_stdio_xml::declaration(semio_s_artifact_stdio_xml::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.host_artifact(semio_s_artifact_stdio_json::declaration(semio_s_artifact_stdio_json::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.host_artifact(semio_s_artifact_stdio_csv::declaration(semio_s_artifact_stdio_csv::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.host_artifact(semio_s_artifact_stdio_tsv::declaration(semio_s_artifact_stdio_tsv::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.host_artifact(semio_s_artifact_stdio_html::declaration(semio_s_artifact_stdio_html::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.registered::<semio_hub_stdio_html_editor_registration::HtmlEditorCreate>(semio_hub_stdio_html_editor_registration::html_editor_registration());
    builder = builder.registered::<semio_hub_stdio_html_viewer_registration::HtmlViewerCreate>(semio_hub_stdio_html_viewer_registration::html_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_csv_editor_registration::CsvEditorCreate>(semio_hub_stdio_csv_editor_registration::csv_editor_registration());
    builder = builder.registered::<semio_hub_stdio_csv_viewer_registration::CsvViewerCreate>(semio_hub_stdio_csv_viewer_registration::csv_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_tsv_editor_registration::TsvEditorCreate>(semio_hub_stdio_tsv_editor_registration::tsv_editor_registration());
    builder = builder.registered::<semio_hub_stdio_tsv_viewer_registration::TsvViewerCreate>(semio_hub_stdio_tsv_viewer_registration::tsv_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_txt_editor_registration::TxtEditorCreate>(semio_hub_stdio_txt_editor_registration::txt_editor_registration());
    builder = builder.registered::<semio_hub_stdio_txt_viewer_registration::TxtViewerCreate>(semio_hub_stdio_txt_viewer_registration::txt_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_json_any_editor_registration::JsonAnyEditorCreate>(semio_hub_stdio_json_any_editor_registration::json_any_editor_registration());
    builder = builder.registered::<semio_hub_stdio_json_any_viewer_registration::JsonAnyViewerCreate>(semio_hub_stdio_json_any_viewer_registration::json_any_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_json_i_json_editor_registration::JsonIJsonEditorCreate>(semio_hub_stdio_json_i_json_editor_registration::json_ijson_editor_registration());
    builder = builder.registered::<semio_hub_stdio_json_i_json_viewer_registration::JsonIJsonViewerCreate>(semio_hub_stdio_json_i_json_viewer_registration::json_ijson_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_xml_any_editor_registration::XmlAnyEditorCreate>(semio_hub_stdio_xml_any_editor_registration::xml_any_editor_registration());
    builder = builder.registered::<semio_hub_stdio_xml_any_viewer_registration::XmlAnyViewerCreate>(semio_hub_stdio_xml_any_viewer_registration::xml_any_viewer_registration());
    builder = builder.registered::<semio_hub_stdio_xml_valid_editor_registration::XmlValidEditorCreate>(semio_hub_stdio_xml_valid_editor_registration::xml_valid_editor_registration());
    builder = builder.registered::<semio_hub_stdio_xml_valid_viewer_registration::XmlValidViewerCreate>(semio_hub_stdio_xml_valid_viewer_registration::xml_valid_viewer_registration());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_txt::artifact_kind().id });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_xml::artifact_kind().id });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_json::artifact_kind().id });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_csv::artifact_kind().id });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_tsv::artifact_kind().id });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_html::artifact_kind().id });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    builder.try_build()
}
