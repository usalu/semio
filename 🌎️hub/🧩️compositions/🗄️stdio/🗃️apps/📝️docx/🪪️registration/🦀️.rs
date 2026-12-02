//! 🪪️ The registration of the apps of `StdioDocxApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `DocxEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn docx_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_docx_base::editor::docx::standards::v_ecma_376::subsets::base::DocxEditor>(semio_s_artifact_stdio_docx_base::editor::docx::standards::v_ecma_376::subsets::base::create_docx_editor())
}

/// 🏭️ Builds the instances of `DocxEditor`.
pub struct DocxEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for DocxEditorCreate {
    type App = semio_hub_stdio_docx_apps::StdioDocxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_docx_base::editor::docx::standards::v_ecma_376::subsets::base::DocxEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `DocxViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn docx_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_docx_base::viewer::docx::standards::v_ecma_376::subsets::base::DocxViewer>(semio_s_artifact_stdio_docx_base::viewer::docx::standards::v_ecma_376::subsets::base::create_docx_viewer())
}

/// 🏭️ Builds the instances of `DocxViewer`.
pub struct DocxViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for DocxViewerCreate {
    type App = semio_hub_stdio_docx_apps::StdioDocxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_docx_base::viewer::docx::standards::v_ecma_376::subsets::base::DocxViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `DocxStrictEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn docx_strict_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_docx_strict::editor::docx::standards::v_ecma_376::subsets::strict::DocxStrictEditor>(semio_s_artifact_stdio_docx_strict::editor::docx::standards::v_ecma_376::subsets::strict::create_docx_strict_editor())
}

/// 🏭️ Builds the instances of `DocxStrictEditor`.
pub struct DocxStrictEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for DocxStrictEditorCreate {
    type App = semio_hub_stdio_docx_apps::StdioDocxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_docx_strict::editor::docx::standards::v_ecma_376::subsets::strict::DocxStrictEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `DocxStrictViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn docx_strict_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_docx_strict::viewer::docx::standards::v_ecma_376::subsets::strict::DocxStrictViewer>(semio_s_artifact_stdio_docx_strict::viewer::docx::standards::v_ecma_376::subsets::strict::create_docx_strict_viewer())
}

/// 🏭️ Builds the instances of `DocxStrictViewer`.
pub struct DocxStrictViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for DocxStrictViewerCreate {
    type App = semio_hub_stdio_docx_apps::StdioDocxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_docx_strict::viewer::docx::standards::v_ecma_376::subsets::strict::DocxStrictViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `DocxTransitionalEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn docx_transitional_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_docx_transitional::editor::docx::standards::v_ecma_376::subsets::transitional::DocxTransitionalEditor>(semio_s_artifact_stdio_docx_transitional::editor::docx::standards::v_ecma_376::subsets::transitional::create_docx_transitional_editor())
}

/// 🏭️ Builds the instances of `DocxTransitionalEditor`.
pub struct DocxTransitionalEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for DocxTransitionalEditorCreate {
    type App = semio_hub_stdio_docx_apps::StdioDocxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_docx_transitional::editor::docx::standards::v_ecma_376::subsets::transitional::DocxTransitionalEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `DocxTransitionalViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn docx_transitional_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_docx_transitional::viewer::docx::standards::v_ecma_376::subsets::transitional::DocxTransitionalViewer>(semio_s_artifact_stdio_docx_transitional::viewer::docx::standards::v_ecma_376::subsets::transitional::create_docx_transitional_viewer())
}

/// 🏭️ Builds the instances of `DocxTransitionalViewer`.
pub struct DocxTransitionalViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for DocxTransitionalViewerCreate {
    type App = semio_hub_stdio_docx_apps::StdioDocxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_docx_transitional::viewer::docx::standards::v_ecma_376::subsets::transitional::DocxTransitionalViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
