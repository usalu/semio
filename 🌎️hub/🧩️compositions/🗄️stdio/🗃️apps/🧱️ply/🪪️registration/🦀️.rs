//! 🪪️ The registration of the apps of `StdioPlyApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `PlyAnyEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn ply_any_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_ply::editor::ply::PlyAnyEditor>(semio_s_artifact_stdio_ply::editor::ply::create_ply_any_editor())
}

/// 🏭️ Builds the instances of `PlyAnyEditor`.
pub struct PlyAnyEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for PlyAnyEditorCreate {
    type App = semio_hub_stdio_ply_apps::StdioPlyApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_ply::editor::ply::PlyAnyEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `PlyAnyViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn ply_any_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_ply::viewer::ply::PlyAnyViewer>(semio_s_artifact_stdio_ply::viewer::ply::create_ply_any_viewer())
}

/// 🏭️ Builds the instances of `PlyAnyViewer`.
pub struct PlyAnyViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for PlyAnyViewerCreate {
    type App = semio_hub_stdio_ply_apps::StdioPlyApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_ply::viewer::ply::PlyAnyViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
