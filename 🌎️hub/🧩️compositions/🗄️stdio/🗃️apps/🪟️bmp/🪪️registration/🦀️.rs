//! 🪪️ The registration of the apps of `StdioBmpApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `BmpEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn bmp_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_bmp::editor::bmp::BmpEditor>(semio_s_artifact_stdio_bmp::editor::bmp::create_bmp_editor())
}

/// 🏭️ Builds the instances of `BmpEditor`.
pub struct BmpEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for BmpEditorCreate {
    type App = semio_hub_stdio_bmp_apps::StdioBmpApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_bmp::editor::bmp::BmpEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `BmpViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn bmp_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_bmp::viewer::bmp::BmpViewer>(semio_s_artifact_stdio_bmp::viewer::bmp::create_bmp_viewer())
}

/// 🏭️ Builds the instances of `BmpViewer`.
pub struct BmpViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for BmpViewerCreate {
    type App = semio_hub_stdio_bmp_apps::StdioBmpApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_bmp::viewer::bmp::BmpViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
