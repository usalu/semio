//! 🪪️ The registration of the apps of `StdioJsonEditorApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `JsonAnyEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn json_any_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_json::editor::json_any::JsonAnyEditor>(semio_s_artifact_stdio_json::editor::json_any::create_json_editor())
}

/// 🏭️ Builds the instances of `JsonAnyEditor`.
pub struct JsonAnyEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for JsonAnyEditorCreate {
    type App = semio_hub_stdio_json_any_editor_apps::StdioJsonEditorApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_json::editor::json_any::JsonAnyEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}
