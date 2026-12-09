//! 🪪️ The registration of the apps of `StdioSemioObjectApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioObjectEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_object_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_object::editor::SemioObjectEditor>(semio_s_artifact_stdio_semio_object::editor::create_semio_object_editor())
}

/// 🏭️ Builds the instances of `SemioObjectEditor`.
pub struct SemioObjectEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioObjectEditorCreate {
    type App = semio_hub_stdio_semio_object_apps::StdioSemioObjectApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_object::editor::SemioObjectEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioObjectViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_object_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_object::viewer::SemioObjectViewer>(semio_s_artifact_stdio_semio_object::viewer::create_semio_object_viewer())
}

/// 🏭️ Builds the instances of `SemioObjectViewer`.
pub struct SemioObjectViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioObjectViewerCreate {
    type App = semio_hub_stdio_semio_object_apps::StdioSemioObjectApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_object::viewer::SemioObjectViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
