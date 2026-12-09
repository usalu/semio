//! 🪪️ The registration of the apps of `StdioSemioGraphApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioGraphEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_graph_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_graph::editor::SemioGraphEditor>(semio_s_artifact_stdio_semio_graph::editor::create_semio_graph_editor())
}

/// 🏭️ Builds the instances of `SemioGraphEditor`.
pub struct SemioGraphEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioGraphEditorCreate {
    type App = semio_hub_stdio_semio_graph_apps::StdioSemioGraphApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_graph::editor::SemioGraphEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioGraphViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_graph_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_graph::viewer::SemioGraphViewer>(semio_s_artifact_stdio_semio_graph::viewer::create_semio_graph_viewer())
}

/// 🏭️ Builds the instances of `SemioGraphViewer`.
pub struct SemioGraphViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioGraphViewerCreate {
    type App = semio_hub_stdio_semio_graph_apps::StdioSemioGraphApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_graph::viewer::SemioGraphViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
