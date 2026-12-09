//! 🪪️ The registration of the apps of `StdioSemioAnyApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioAnyEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_any_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio::editor::SemioAnyEditor>(semio_s_artifact_stdio_semio::editor::create_semio_base_editor())
}

/// 🏭️ Builds the instances of `SemioAnyEditor`.
pub struct SemioAnyEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioAnyEditorCreate {
    type App = semio_hub_stdio_semio_any_apps::StdioSemioAnyApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio::editor::SemioAnyEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioAnyViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_any_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio::viewer::SemioAnyViewer>(semio_s_artifact_stdio_semio::viewer::create_semio_base_viewer())
}

/// 🏭️ Builds the instances of `SemioAnyViewer`.
pub struct SemioAnyViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioAnyViewerCreate {
    type App = semio_hub_stdio_semio_any_apps::StdioSemioAnyApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio::viewer::SemioAnyViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
