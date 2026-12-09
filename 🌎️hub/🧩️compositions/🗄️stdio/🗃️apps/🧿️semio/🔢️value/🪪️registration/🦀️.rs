//! 🪪️ The registration of the apps of `StdioSemioValueApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioValueEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_value_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_value::editor::SemioValueEditor>(semio_s_artifact_stdio_semio_value::editor::create_semio_value_editor())
}

/// 🏭️ Builds the instances of `SemioValueEditor`.
pub struct SemioValueEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioValueEditorCreate {
    type App = semio_hub_stdio_semio_value_apps::StdioSemioValueApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_value::editor::SemioValueEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioValueViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_value_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_value::viewer::SemioValueViewer>(semio_s_artifact_stdio_semio_value::viewer::create_semio_value_viewer())
}

/// 🏭️ Builds the instances of `SemioValueViewer`.
pub struct SemioValueViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioValueViewerCreate {
    type App = semio_hub_stdio_semio_value_apps::StdioSemioValueApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_value::viewer::SemioValueViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
