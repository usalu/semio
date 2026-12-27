//! 🧩️ Typed runtime assembly published from artifact-owned composition contributions.

#![recursion_limit = "512"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The present owner-authored runtime app contributions.
    pub enum StdioVideoApps: PluginApp {
        Mp4Editor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_mp4::editor::mp4::Mp4Editor>>),
        Mp4Viewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_mp4::viewer::mp4::Mp4Viewer>>),
        AviEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_avi::editor::avi::AviEditor>>),
        AviViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_avi::viewer::avi::AviViewer>>),
    }
}

/// 🔌️ Builds the exact present artifact and app contributions.
pub fn plugin() -> Result<Plugin<StdioVideoApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioVideoApps>::new("stdio-video").label(semio_plugin::LocalizedLabel::native("Stdio Video", "Stdio Video")).version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-video").schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_mp4::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_avi::assembly()?.into_runtime()?);
    let mut native_factories = Vec::new();
    native_factories.extend(semio_s_artifact_stdio_mp4::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.mp4.v1")));
    native_factories.extend(semio_s_artifact_stdio_avi::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.avi.v1")));
    for kind in semio_hub_stdio_catalog_projection::native_codec_kind_specs(native_factories)? { builder = builder.artifact_kind(kind); }
    builder = builder.contributes_topic(semio_hub_stdio_catalog_projection::hosted_artifact_catalog_contribution_for("stdio-video", "semio:stdio-video", &[semio_s_artifact_stdio_mp4::contribution(), semio_s_artifact_stdio_avi::contribution()])?);
    builder = builder.editor::<semio_s_artifact_stdio_mp4::editor::mp4::Mp4Editor>(semio_s_artifact_stdio_mp4::editor::mp4::create_mp4_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_mp4::viewer::mp4::Mp4Viewer>(semio_s_artifact_stdio_mp4::viewer::mp4::create_mp4_viewer());
    builder = builder.editor::<semio_s_artifact_stdio_avi::editor::avi::AviEditor>(semio_s_artifact_stdio_avi::editor::avi::create_avi_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_avi::viewer::avi::AviViewer>(semio_s_artifact_stdio_avi::viewer::avi::create_avi_viewer());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_mp4::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_avi::definition()?.identity().as_str().into() });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    let mut plugin = builder.try_build()?;
    plugin.manifest.tags = vec!["stdio".into(), "video".into()];
    Ok(plugin)
}
