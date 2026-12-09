//! 🪪️ The registration of the apps of `StdioSemioAnimationApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioAnimationEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_animation_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_animation::editor::SemioAnimationEditor>(semio_s_artifact_stdio_semio_animation::editor::create_semio_animation_editor())
}

/// 🏭️ Builds the instances of `SemioAnimationEditor`.
pub struct SemioAnimationEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioAnimationEditorCreate {
    type App = semio_hub_stdio_semio_animation_apps::StdioSemioAnimationApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_animation::editor::SemioAnimationEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioAnimationViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_animation_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_animation::viewer::SemioAnimationViewer>(semio_s_artifact_stdio_semio_animation::viewer::create_semio_animation_viewer())
}

/// 🏭️ Builds the instances of `SemioAnimationViewer`.
pub struct SemioAnimationViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioAnimationViewerCreate {
    type App = semio_hub_stdio_semio_animation_apps::StdioSemioAnimationApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_animation::viewer::SemioAnimationViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
