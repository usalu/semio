//! 🪪️ The registration of the apps of `StdioSemioTableApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioTableEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_table_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_table::editor::SemioTableEditor>(semio_s_artifact_stdio_semio_table::editor::create_semio_table_editor())
}

/// 🏭️ Builds the instances of `SemioTableEditor`.
pub struct SemioTableEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioTableEditorCreate {
    type App = semio_hub_stdio_semio_table_apps::StdioSemioTableApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_table::editor::SemioTableEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioTableViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_table_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_table::viewer::SemioTableViewer>(semio_s_artifact_stdio_semio_table::viewer::create_semio_table_viewer())
}

/// 🏭️ Builds the instances of `SemioTableViewer`.
pub struct SemioTableViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioTableViewerCreate {
    type App = semio_hub_stdio_semio_table_apps::StdioSemioTableApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_table::viewer::SemioTableViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
