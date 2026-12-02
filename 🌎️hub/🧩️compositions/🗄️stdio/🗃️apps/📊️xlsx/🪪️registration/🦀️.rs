//! 🪪️ The registration of the apps of `StdioXlsxApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `XlsxEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn xlsx_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::XlsxEditor>(semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::create_xlsx_editor())
}

/// 🏭️ Builds the instances of `XlsxEditor`.
pub struct XlsxEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for XlsxEditorCreate {
    type App = semio_hub_stdio_xlsx_apps::StdioXlsxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_xlsx_base::editor::xlsx::standards::v_ecma_376::subsets::base::XlsxEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `XlsxViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn xlsx_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_xlsx_base::viewer::xlsx::standards::v_ecma_376::subsets::base::XlsxViewer>(semio_s_artifact_stdio_xlsx_base::viewer::xlsx::standards::v_ecma_376::subsets::base::create_xlsx_viewer())
}

/// 🏭️ Builds the instances of `XlsxViewer`.
pub struct XlsxViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for XlsxViewerCreate {
    type App = semio_hub_stdio_xlsx_apps::StdioXlsxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_xlsx_base::viewer::xlsx::standards::v_ecma_376::subsets::base::XlsxViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `XlsxStrictEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn xlsx_strict_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_xlsx_strict::editor::xlsx::standards::v_ecma_376::subsets::strict::XlsxStrictEditor>(semio_s_artifact_stdio_xlsx_strict::editor::xlsx::standards::v_ecma_376::subsets::strict::create_xlsx_strict_editor())
}

/// 🏭️ Builds the instances of `XlsxStrictEditor`.
pub struct XlsxStrictEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for XlsxStrictEditorCreate {
    type App = semio_hub_stdio_xlsx_apps::StdioXlsxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_xlsx_strict::editor::xlsx::standards::v_ecma_376::subsets::strict::XlsxStrictEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `XlsxStrictViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn xlsx_strict_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_xlsx_strict::viewer::xlsx::standards::v_ecma_376::subsets::strict::XlsxStrictViewer>(semio_s_artifact_stdio_xlsx_strict::viewer::xlsx::standards::v_ecma_376::subsets::strict::create_xlsx_strict_viewer())
}

/// 🏭️ Builds the instances of `XlsxStrictViewer`.
pub struct XlsxStrictViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for XlsxStrictViewerCreate {
    type App = semio_hub_stdio_xlsx_apps::StdioXlsxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_xlsx_strict::viewer::xlsx::standards::v_ecma_376::subsets::strict::XlsxStrictViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `XlsxTransitionalEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn xlsx_transitional_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::XlsxTransitionalEditor>(semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::create_xlsx_transitional_editor())
}

/// 🏭️ Builds the instances of `XlsxTransitionalEditor`.
pub struct XlsxTransitionalEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for XlsxTransitionalEditorCreate {
    type App = semio_hub_stdio_xlsx_apps::StdioXlsxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_xlsx_transitional::editor::xlsx::standards::v_ecma_376::subsets::transitional::XlsxTransitionalEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `XlsxTransitionalViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn xlsx_transitional_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_xlsx_transitional::viewer::xlsx::standards::v_ecma_376::subsets::transitional::XlsxTransitionalViewer>(semio_s_artifact_stdio_xlsx_transitional::viewer::xlsx::standards::v_ecma_376::subsets::transitional::create_xlsx_transitional_viewer())
}

/// 🏭️ Builds the instances of `XlsxTransitionalViewer`.
pub struct XlsxTransitionalViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for XlsxTransitionalViewerCreate {
    type App = semio_hub_stdio_xlsx_apps::StdioXlsxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_xlsx_transitional::viewer::xlsx::standards::v_ecma_376::subsets::transitional::XlsxTransitionalViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
