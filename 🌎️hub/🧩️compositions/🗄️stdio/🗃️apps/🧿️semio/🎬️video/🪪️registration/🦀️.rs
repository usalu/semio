//! 🪪️ The registration of the apps of `StdioSemioVideoApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioVideoEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_video_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_video::editor::SemioVideoEditor>(semio_s_artifact_stdio_semio_video::editor::create_semio_video_editor())
}

/// 🏭️ Builds the instances of `SemioVideoEditor`.
pub struct SemioVideoEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioVideoEditorCreate {
    type App = semio_hub_stdio_semio_video_apps::StdioSemioVideoApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_video::editor::SemioVideoEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioVideoViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_video_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_video::viewer::SemioVideoViewer>(semio_s_artifact_stdio_semio_video::viewer::create_semio_video_viewer())
}

/// 🏭️ Builds the instances of `SemioVideoViewer`.
pub struct SemioVideoViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioVideoViewerCreate {
    type App = semio_hub_stdio_semio_video_apps::StdioSemioVideoApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_video::viewer::SemioVideoViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
