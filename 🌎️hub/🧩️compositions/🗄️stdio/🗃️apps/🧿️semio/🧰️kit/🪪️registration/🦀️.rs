//! 🪪️ The registration of the apps of `StdioSemioKitApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioKitEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_kit_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_kit::editor::SemioKitEditor>(semio_s_artifact_stdio_semio_kit::editor::create_semio_kit_editor())
}

/// 🏭️ Builds the instances of `SemioKitEditor`.
pub struct SemioKitEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioKitEditorCreate {
    type App = semio_hub_stdio_semio_kit_apps::StdioSemioKitApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_kit::editor::SemioKitEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioKitViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_kit_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_kit::viewer::SemioKitViewer>(semio_s_artifact_stdio_semio_kit::viewer::create_semio_kit_viewer())
}

/// 🏭️ Builds the instances of `SemioKitViewer`.
pub struct SemioKitViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioKitViewerCreate {
    type App = semio_hub_stdio_semio_kit_apps::StdioSemioKitApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_kit::viewer::SemioKitViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
