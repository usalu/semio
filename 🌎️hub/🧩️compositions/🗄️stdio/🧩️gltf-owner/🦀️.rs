//! 🧊️ glTF-only composition of the Stdio plugin identity: it owns the glTF artifact kind the glTF editor hosts, and nothing else.

#![recursion_limit = "512"]

use semio_plugin::kernel::ActivationEvent;
use semio_plugin::{ExecutionMode, Plugin, PluginAssemblyError};
use semio_plugin_reactor_app::NoPluginApp;

/// 🔌️ Builds the glTF ownership from the artifact-owned declaration.
pub fn plugin() -> Result<Plugin<NoPluginApp>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, NoPluginApp>::new("stdio")
        .label(semio_plugin::LocalizedLabel::native("Stdio", "Stdio"))
        .version(env!("CARGO_PKG_VERSION"))
        .package_id("semio:stdio")
        .schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS);
    semio_s_artifact_stdio_contract::register_io_entries("gltf", semio_s_artifact_stdio_gltf::carrier_entries())?;
    builder = builder.artifact(semio_s_artifact_stdio_gltf::declaration(semio_s_artifact_stdio_gltf::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_gltf::artifact_kind().id });
    builder = builder.execution(ExecutionMode::Isolated);
    builder.try_build()
}

semio_plugin::plugin_exports!(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, plugin, NoPluginApp);
