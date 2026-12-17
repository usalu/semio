//! 🪪️ The registration of the apps of `StdioXlsxTransitionalEditorApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `XlsxTransitionalEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn xlsx_transitional_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::XlsxTransitionalEditor>(semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::create_xlsx_transitional_editor())
}

/// 🏭️ Builds the instances of `XlsxTransitionalEditor`.
pub struct XlsxTransitionalEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for XlsxTransitionalEditorCreate {
    type App = semio_hub_stdio_xlsx_transitional_editor_apps::StdioXlsxTransitionalEditorApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::XlsxTransitionalEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}
