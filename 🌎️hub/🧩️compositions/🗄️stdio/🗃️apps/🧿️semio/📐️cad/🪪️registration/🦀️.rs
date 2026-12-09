//! 🪪️ The registration of the apps of `StdioSemioCadApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioCadEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_cad_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_cad::editor::SemioCadEditor>(semio_s_artifact_stdio_semio_cad::editor::create_semio_cad_editor())
}

/// 🏭️ Builds the instances of `SemioCadEditor`.
pub struct SemioCadEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioCadEditorCreate {
    type App = semio_hub_stdio_semio_cad_apps::StdioSemioCadApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_cad::editor::SemioCadEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioCadViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_cad_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_cad::viewer::SemioCadViewer>(semio_s_artifact_stdio_semio_cad::viewer::create_semio_cad_viewer())
}

/// 🏭️ Builds the instances of `SemioCadViewer`.
pub struct SemioCadViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioCadViewerCreate {
    type App = semio_hub_stdio_semio_cad_apps::StdioSemioCadApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_cad::viewer::SemioCadViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
