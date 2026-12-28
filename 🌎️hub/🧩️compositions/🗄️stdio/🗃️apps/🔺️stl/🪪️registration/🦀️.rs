//! 🪪️ The registration of the apps of `StdioStlApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `StlAnyEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn stl_any_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_stl::editor::stl::StlAnyEditor>(semio_s_artifact_stdio_stl::editor::stl::create_stl_any_editor())
}

/// 🏭️ Builds the instances of `StlAnyEditor`.
pub struct StlAnyEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StlAnyEditorCreate {
    type App = semio_hub_stdio_stl_apps::StdioStlApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_stl::editor::stl::StlAnyEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `StlAnyViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn stl_any_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_stl::viewer::stl::StlAnyViewer>(semio_s_artifact_stdio_stl::viewer::stl::create_stl_any_viewer())
}

/// 🏭️ Builds the instances of `StlAnyViewer`.
pub struct StlAnyViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StlAnyViewerCreate {
    type App = semio_hub_stdio_stl_apps::StdioStlApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_stl::viewer::stl::StlAnyViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
