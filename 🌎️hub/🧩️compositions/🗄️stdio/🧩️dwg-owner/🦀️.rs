//! 🖊️ DWG-only composition of the Stdio plugin identity: it owns the DWG artifact kind the DWG editors host, and nothing else.

#![recursion_limit = "512"]

use semio_plugin::kernel::ActivationEvent;
use semio_plugin::{ExecutionMode, Plugin, PluginAssemblyError};
use semio_plugin_reactor_app::NoPluginApp;

/// 🔌️ Builds the DWG ownership from the artifact-owned declaration.
pub fn plugin() -> Result<Plugin<NoPluginApp>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, NoPluginApp>::new("stdio")
        .label(semio_plugin::LocalizedLabel::native("Stdio", "Stdio"))
        .version(env!("CARGO_PKG_VERSION"))
        .package_id("semio:stdio")
        .schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS);
    builder = builder.artifact(semio_s_artifact_stdio_dwg::declaration(semio_s_artifact_stdio_dwg::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_dwg::artifact_kind().id });
    builder = builder.execution(ExecutionMode::Isolated);
    builder.try_build()
}

semio_plugin::plugin_exports!(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, plugin, NoPluginApp);
