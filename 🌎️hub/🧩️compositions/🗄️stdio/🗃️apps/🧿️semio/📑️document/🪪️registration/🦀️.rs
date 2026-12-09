//! 🪪️ The registration of the apps of `StdioSemioDocumentApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SemioDocumentEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_document_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_semio_document::editor::SemioDocumentEditor>(semio_s_artifact_stdio_semio_document::editor::create_semio_document_editor())
}

/// 🏭️ Builds the instances of `SemioDocumentEditor`.
pub struct SemioDocumentEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioDocumentEditorCreate {
    type App = semio_hub_stdio_semio_document_apps::StdioSemioDocumentApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_semio_document::editor::SemioDocumentEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SemioDocumentViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn semio_document_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_semio_document::viewer::SemioDocumentViewer>(semio_s_artifact_stdio_semio_document::viewer::create_semio_document_viewer())
}

/// 🏭️ Builds the instances of `SemioDocumentViewer`.
pub struct SemioDocumentViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SemioDocumentViewerCreate {
    type App = semio_hub_stdio_semio_document_apps::StdioSemioDocumentApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_semio_document::viewer::SemioDocumentViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
