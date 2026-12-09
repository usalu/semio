//! 🪪️ The registration of the apps of `StdioSemioDrawingApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioDrawingEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_drawing_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_drawing::editor::SemioDrawingEditor>(semio_s_artifact_stdio_semio_drawing::editor::create_semio_drawing_editor())
}

/// 🏭️ Builds the instances of `SemioDrawingEditor`.
pub struct SemioDrawingEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioDrawingEditorCreate {
    type App = semio_hub_stdio_semio_drawing_apps::StdioSemioDrawingApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_drawing::editor::SemioDrawingEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioDrawingViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_drawing_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_drawing::viewer::SemioDrawingViewer>(semio_s_artifact_stdio_semio_drawing::viewer::create_semio_drawing_viewer())
}

/// 🏭️ Builds the instances of `SemioDrawingViewer`.
pub struct SemioDrawingViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioDrawingViewerCreate {
    type App = semio_hub_stdio_semio_drawing_apps::StdioSemioDrawingApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_drawing::viewer::SemioDrawingViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
