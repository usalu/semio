//! 🪪️ The registration of the apps of `StdioSemioFlowApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioFlowEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_flow_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_flow::editor::SemioFlowEditor>(semio_s_artifact_stdio_semio_flow::editor::create_semio_flow_editor())
}

/// 🏭️ Builds the instances of `SemioFlowEditor`.
pub struct SemioFlowEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioFlowEditorCreate {
    type App = semio_hub_stdio_semio_flow_apps::StdioSemioFlowApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_flow::editor::SemioFlowEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioFlowViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_flow_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_flow::viewer::SemioFlowViewer>(semio_s_artifact_stdio_semio_flow::viewer::create_semio_flow_viewer())
}

/// 🏭️ Builds the instances of `SemioFlowViewer`.
pub struct SemioFlowViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioFlowViewerCreate {
    type App = semio_hub_stdio_semio_flow_apps::StdioSemioFlowApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_flow::viewer::SemioFlowViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
