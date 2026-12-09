//! 🪪️ The registration of the apps of `StdioSemioAudioApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioAudioEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_audio_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_audio::editor::SemioAudioEditor>(semio_s_artifact_stdio_semio_audio::editor::create_semio_audio_editor())
}

/// 🏭️ Builds the instances of `SemioAudioEditor`.
pub struct SemioAudioEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioAudioEditorCreate {
    type App = semio_hub_stdio_semio_audio_apps::StdioSemioAudioApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_audio::editor::SemioAudioEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioAudioViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_audio_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_audio::viewer::SemioAudioViewer>(semio_s_artifact_stdio_semio_audio::viewer::create_semio_audio_viewer())
}

/// 🏭️ Builds the instances of `SemioAudioViewer`.
pub struct SemioAudioViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioAudioViewerCreate {
    type App = semio_hub_stdio_semio_audio_apps::StdioSemioAudioApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_audio::viewer::SemioAudioViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
