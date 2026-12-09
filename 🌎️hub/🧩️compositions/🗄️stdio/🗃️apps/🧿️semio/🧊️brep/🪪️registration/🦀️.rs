//! 🪪️ The registration of the apps of `StdioSemioBrepApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioBrepEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_brep_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_brep::editor::SemioBrepEditor>(semio_s_artifact_stdio_semio_brep::editor::create_semio_brep_editor())
}

/// 🏭️ Builds the instances of `SemioBrepEditor`.
pub struct SemioBrepEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioBrepEditorCreate {
    type App = semio_hub_stdio_semio_brep_apps::StdioSemioBrepApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_brep::editor::SemioBrepEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioBrepViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_brep_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_brep::viewer::SemioBrepViewer>(semio_s_artifact_stdio_semio_brep::viewer::create_semio_brep_viewer())
}

/// 🏭️ Builds the instances of `SemioBrepViewer`.
pub struct SemioBrepViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioBrepViewerCreate {
    type App = semio_hub_stdio_semio_brep_apps::StdioSemioBrepApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_brep::viewer::SemioBrepViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
