//! 🪪️ The registration of the apps of `StdioSemioMeshApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioMeshEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_mesh_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_mesh::editor::SemioMeshEditor>(semio_s_artifact_stdio_semio_mesh::editor::create_semio_mesh_editor())
}

/// 🏭️ Builds the instances of `SemioMeshEditor`.
pub struct SemioMeshEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioMeshEditorCreate {
    type App = semio_hub_stdio_semio_mesh_apps::StdioSemioMeshApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_mesh::editor::SemioMeshEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioMeshViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_mesh_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_mesh::viewer::SemioMeshViewer>(semio_s_artifact_stdio_semio_mesh::viewer::create_semio_mesh_viewer())
}

/// 🏭️ Builds the instances of `SemioMeshViewer`.
pub struct SemioMeshViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioMeshViewerCreate {
    type App = semio_hub_stdio_semio_mesh_apps::StdioSemioMeshApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_mesh::viewer::SemioMeshViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
