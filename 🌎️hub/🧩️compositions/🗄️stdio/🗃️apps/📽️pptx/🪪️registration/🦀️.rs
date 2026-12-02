//! 🪪️ The registration of the apps of `StdioPptxApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `PptxEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn pptx_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_pptx_base::editor::pptx::standards::v_ecma_376::subsets::base::PptxEditor>(semio_s_artifact_stdio_pptx_base::editor::pptx::standards::v_ecma_376::subsets::base::create_pptx_editor())
}

/// 🏭️ Builds the instances of `PptxEditor`.
pub struct PptxEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for PptxEditorCreate {
    type App = semio_hub_stdio_pptx_apps::StdioPptxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_pptx_base::editor::pptx::standards::v_ecma_376::subsets::base::PptxEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `PptxViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn pptx_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_pptx_base::viewer::pptx::standards::v_ecma_376::subsets::base::PptxViewer>(semio_s_artifact_stdio_pptx_base::viewer::pptx::standards::v_ecma_376::subsets::base::create_pptx_viewer())
}

/// 🏭️ Builds the instances of `PptxViewer`.
pub struct PptxViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for PptxViewerCreate {
    type App = semio_hub_stdio_pptx_apps::StdioPptxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_pptx_base::viewer::pptx::standards::v_ecma_376::subsets::base::PptxViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `PptxStrictEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn pptx_strict_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_pptx_strict::editor::pptx::standards::v_ecma_376::subsets::strict::PptxStrictEditor>(semio_s_artifact_stdio_pptx_strict::editor::pptx::standards::v_ecma_376::subsets::strict::create_pptx_strict_editor())
}

/// 🏭️ Builds the instances of `PptxStrictEditor`.
pub struct PptxStrictEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for PptxStrictEditorCreate {
    type App = semio_hub_stdio_pptx_apps::StdioPptxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_pptx_strict::editor::pptx::standards::v_ecma_376::subsets::strict::PptxStrictEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `PptxStrictViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn pptx_strict_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_pptx_strict::viewer::pptx::standards::v_ecma_376::subsets::strict::PptxStrictViewer>(semio_s_artifact_stdio_pptx_strict::viewer::pptx::standards::v_ecma_376::subsets::strict::create_pptx_strict_viewer())
}

/// 🏭️ Builds the instances of `PptxStrictViewer`.
pub struct PptxStrictViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for PptxStrictViewerCreate {
    type App = semio_hub_stdio_pptx_apps::StdioPptxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_pptx_strict::viewer::pptx::standards::v_ecma_376::subsets::strict::PptxStrictViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `PptxTransitionalEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn pptx_transitional_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_pptx_transitional::editor::pptx::standards::v_ecma_376::subsets::transitional::PptxTransitionalEditor>(semio_s_artifact_stdio_pptx_transitional::editor::pptx::standards::v_ecma_376::subsets::transitional::create_pptx_transitional_editor())
}

/// 🏭️ Builds the instances of `PptxTransitionalEditor`.
pub struct PptxTransitionalEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for PptxTransitionalEditorCreate {
    type App = semio_hub_stdio_pptx_apps::StdioPptxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_pptx_transitional::editor::pptx::standards::v_ecma_376::subsets::transitional::PptxTransitionalEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `PptxTransitionalViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn pptx_transitional_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_pptx_transitional::viewer::pptx::standards::v_ecma_376::subsets::transitional::PptxTransitionalViewer>(semio_s_artifact_stdio_pptx_transitional::viewer::pptx::standards::v_ecma_376::subsets::transitional::create_pptx_transitional_viewer())
}

/// 🏭️ Builds the instances of `PptxTransitionalViewer`.
pub struct PptxTransitionalViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for PptxTransitionalViewerCreate {
    type App = semio_hub_stdio_pptx_apps::StdioPptxApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_pptx_transitional::viewer::pptx::standards::v_ecma_376::subsets::transitional::PptxTransitionalViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
