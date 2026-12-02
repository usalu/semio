//! 🪪️ The registration of the apps of `StdioIdmlApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `IdmlEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn idml_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_idml_any::editor::IdmlEditor>(semio_s_artifact_stdio_idml_any::editor::create_idml_editor())
}

/// 🏭️ Builds the instances of `IdmlEditor`.
pub struct IdmlEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for IdmlEditorCreate {
    type App = semio_hub_stdio_idml_apps::StdioIdmlApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_idml_any::editor::IdmlEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `IdmlViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn idml_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_idml_any::viewer::IdmlViewer>(semio_s_artifact_stdio_idml_any::viewer::create_idml_viewer())
}

/// 🏭️ Builds the instances of `IdmlViewer`.
pub struct IdmlViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for IdmlViewerCreate {
    type App = semio_hub_stdio_idml_apps::StdioIdmlApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_idml_any::viewer::IdmlViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
