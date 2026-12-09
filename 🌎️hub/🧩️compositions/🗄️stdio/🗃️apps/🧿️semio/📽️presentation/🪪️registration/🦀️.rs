//! 🪪️ The registration of the apps of `StdioSemioPresentationApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioPresentationEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_presentation_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_presentation::editor::SemioPresentationEditor>(semio_s_artifact_stdio_semio_presentation::editor::create_semio_presentation_editor())
}

/// 🏭️ Builds the instances of `SemioPresentationEditor`.
pub struct SemioPresentationEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioPresentationEditorCreate {
    type App = semio_hub_stdio_semio_presentation_apps::StdioSemioPresentationApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_presentation::editor::SemioPresentationEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioPresentationViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_presentation_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_presentation::viewer::SemioPresentationViewer>(semio_s_artifact_stdio_semio_presentation::viewer::create_semio_presentation_viewer())
}

/// 🏭️ Builds the instances of `SemioPresentationViewer`.
pub struct SemioPresentationViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioPresentationViewerCreate {
    type App = semio_hub_stdio_semio_presentation_apps::StdioSemioPresentationApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_presentation::viewer::SemioPresentationViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
