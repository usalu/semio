//! 🪪️ The registration of the apps of `StdioSemioImageApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioImageEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_image_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_image::editor::SemioImageEditor>(semio_s_artifact_stdio_semio_image::editor::create_semio_image_editor())
}

/// 🏭️ Builds the instances of `SemioImageEditor`.
pub struct SemioImageEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioImageEditorCreate {
    type App = semio_hub_stdio_semio_image_apps::StdioSemioImageApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_image::editor::SemioImageEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioImageViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_image_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_image::viewer::SemioImageViewer>(semio_s_artifact_stdio_semio_image::viewer::create_semio_image_viewer())
}

/// 🏭️ Builds the instances of `SemioImageViewer`.
pub struct SemioImageViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioImageViewerCreate {
    type App = semio_hub_stdio_semio_image_apps::StdioSemioImageApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_image::viewer::SemioImageViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
