//! 🧊️ glTF-only composition of the Stdio Mesh plugin identity: the glTF editor and viewer and nothing else.

#![recursion_limit = "512"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Mounted dispatch of the glTF editor and viewer.
    pub enum StdioGltfApps: PluginApp {
        StdioGltfEditorApps(semio_hub_stdio_gltf_editor_apps::StdioGltfEditorApps),
        StdioGltfViewerApps(semio_hub_stdio_gltf_viewer_apps::StdioGltfViewerApps),
    }
}

/// 🔌️ Builds the glTF contribution from the artifact-owned registrations.
pub fn plugin() -> Result<Plugin<StdioGltfApps>, PluginAssemblyError> {
    let mut builder = semio_plugin::PluginBuilder::<semio_plugin::NeedsLabel, StdioGltfApps>::new("stdio-mesh")
        .label(semio_plugin::LocalizedLabel::native("Stdio Mesh", "Stdio Netz"))
        .version(env!("CARGO_PKG_VERSION"))
        .package_id("semio:stdio-mesh")
        .schema_documents("stdio", semio_s_artifact_stdio_contract::STDIO_REGISTRY_SCHEMA_DOCUMENTS)
        .depends_on("stdio", semio_framework::tree_pin!());
    semio_s_artifact_stdio_contract::register_io_entries("gltf", semio_s_artifact_stdio_gltf::carrier_entries())?;
    builder = builder.host_artifact(semio_s_artifact_stdio_gltf::declaration(semio_s_artifact_stdio_gltf::definition()?).map_err(PluginAssemblyError::definition)?);
    builder = builder.registered::<semio_hub_stdio_gltf_editor_registration::GltfAnyEditorCreate>(semio_hub_stdio_gltf_editor_registration::gltf_any_editor_registration());
    builder = builder.registered::<semio_hub_stdio_gltf_viewer_registration::GltfAnyViewerCreate>(semio_hub_stdio_gltf_viewer_registration::gltf_any_viewer_registration());
    builder = builder.activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_stdio_gltf::artifact_kind().id });
    builder = builder.execution(ExecutionMode::Isolated).requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist contributed editor operations to the open document".into(), optional: false });
    builder.try_build()
}

semio_plugin::plugin_exports!(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, plugin, StdioGltfApps);
