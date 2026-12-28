//! 🪪️ The registration of the apps of `StdioGltfViewerApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The viewer registration of `GltfAnyViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn gltf_any_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_gltf_editor::viewer::gltf::GltfAnyViewer>(semio_s_artifact_stdio_gltf_editor::viewer::gltf::create_gltf_any_viewer())
}

/// 🏭️ Builds the instances of `GltfAnyViewer`.
pub struct GltfAnyViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for GltfAnyViewerCreate {
    type App = semio_hub_stdio_gltf_viewer_apps::StdioGltfViewerApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_gltf_editor::viewer::gltf::GltfAnyViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
