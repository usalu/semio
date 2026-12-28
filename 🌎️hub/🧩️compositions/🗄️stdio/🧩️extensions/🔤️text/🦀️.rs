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
        StdioHtmlEditorApps(semio_hub_stdio_html_editor_apps::StdioHtmlEditorApps),
        StdioHtmlViewerApps(semio_hub_stdio_html_viewer_apps::StdioHtmlViewerApps),
    }
}

/// 🔌️ Builds the exact present artifact and app contributions.
pub fn plugin() -> Result<Plugin<StdioTextApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioTextApps>::new("stdio-text").label(semio_plugin::LocalizedLabel::native("Stdio Text", "Stdio Text")).version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-text").schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_txt::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_xml::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_json::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_html::assembly()?.into_runtime()?);
    let mut native_factories = Vec::new();
    native_factories.extend(semio_s_artifact_stdio_txt::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.txt.v1")));
    native_factories.extend(semio_s_artifact_stdio_xml::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.xml.v1")));
    native_factories.extend(semio_s_artifact_stdio_json::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.json.v1")));
    native_factories.extend(semio_s_artifact_stdio_html::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.html.v1")));
    for kind in semio_hub_stdio_catalog_projection::native_codec_kind_specs(native_factories)? { builder = builder.artifact_kind(kind); }
    builder = builder.contributes_topic(semio_hub_stdio_catalog_projection::hosted_artifact_catalog_contribution_for("stdio-text", "semio:stdio-text", &[semio_s_artifact_stdio_txt::contribution(), semio_s_artifact_stdio_xml::contribution(), semio_s_artifact_stdio_json::contribution(), semio_s_artifact_stdio_html::contribution()])?);
    builder = builder.registered::<semio_hub_stdio_html_editor_registration::HtmlEditorCreate>(semio_hub_stdio_html_editor_registration::html_editor_registration());
    builder = builder.registered::<semio_hub_stdio_html_viewer_registration::HtmlViewerCreate>(semio_hub_stdio_html_viewer_registration::html_viewer_registration());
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
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_txt::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_xml::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_json::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_html::definition()?.identity().as_str().into() });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    let mut plugin = builder.try_build()?;
    plugin.manifest.tags = vec!["stdio".into()];
    Ok(plugin)
}
