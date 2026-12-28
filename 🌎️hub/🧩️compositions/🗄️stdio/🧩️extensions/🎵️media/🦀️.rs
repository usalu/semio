//! 🧩️ Typed runtime assembly published from artifact-owned composition contributions.

#![recursion_limit = "512"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ The present owner-authored runtime app contributions.
    pub enum StdioMediaApps: PluginApp {
        Mp3Editor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_mp3::editor::mp3::Mp3Editor>>),
        Mp3Viewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_mp3::viewer::mp3::Mp3Viewer>>),
        WavEditor(VcsArtifactApp<EditorApp<semio_s_artifact_stdio_wav::editor::wav::WavEditor>>),
        WavViewer(VcsArtifactApp<ViewerApp<semio_s_artifact_stdio_wav::viewer::wav::WavViewer>>),
    }
}

/// 🔌️ Builds the exact present artifact and app contributions.
pub fn plugin() -> Result<Plugin<StdioMediaApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioMediaApps>::new("stdio-media").label(semio_plugin::LocalizedLabel::native("Stdio Audio", "Stdio-Audio")).version(env!("CARGO_PKG_VERSION")).package_id("semio:stdio-media").schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS).depends_on("stdio", semio_framework::tree_pin!());
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_mp3::assembly()?.into_runtime()?);
    builder = builder.runtime_host_artifact(semio_s_artifact_stdio_wav::assembly()?.into_runtime()?);
    let mut native_factories = Vec::new();
    native_factories.extend(semio_s_artifact_stdio_mp3::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.mp3.v1")));
    native_factories.extend(semio_s_artifact_stdio_wav::native_codecs().into_iter().filter(|factory| matches!(factory.id, "stdio.native.wav.v1")));
    for kind in semio_hub_stdio_catalog_projection::native_codec_kind_specs(native_factories)? { builder = builder.artifact_kind(kind); }
    builder = builder.contributes_topic(semio_hub_stdio_catalog_projection::hosted_artifact_catalog_contribution_for("stdio-media", "semio:stdio-media", &[semio_s_artifact_stdio_mp3::contribution(), semio_s_artifact_stdio_wav::contribution()])?);
    builder = builder.editor::<semio_s_artifact_stdio_mp3::editor::mp3::Mp3Editor>(semio_s_artifact_stdio_mp3::editor::mp3::create_mp3_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_mp3::viewer::mp3::Mp3Viewer>(semio_s_artifact_stdio_mp3::viewer::mp3::create_mp3_viewer());
    builder = builder.editor::<semio_s_artifact_stdio_wav::editor::wav::WavEditor>(semio_s_artifact_stdio_wav::editor::wav::create_wav_editor());
    builder = builder.viewer::<semio_s_artifact_stdio_wav::viewer::wav::WavViewer>(semio_s_artifact_stdio_wav::viewer::wav::create_wav_viewer());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_mp3::definition()?.identity().as_str().into() });
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_wav::definition()?.identity().as_str().into() });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    let mut plugin = builder.try_build()?;
    plugin.manifest.tags = vec!["stdio".into()];
    Ok(plugin)
}
