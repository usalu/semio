//! 🪪️ The registration of the apps of `StdioMarkdownEditorApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `MdEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn md_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_md::editor::md::MdEditor>(semio_s_artifact_stdio_md::editor::md::create_md_editor())
}

/// 🏭️ Builds the instances of `MdEditor`.
pub struct MdEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for MdEditorCreate {
    type App = semio_hub_stdio_md_editor_apps::StdioMarkdownEditorApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_md::editor::md::MdEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}
