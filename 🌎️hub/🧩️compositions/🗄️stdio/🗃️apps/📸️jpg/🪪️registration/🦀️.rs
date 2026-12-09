//! 🪪️ The registration of the apps of `StdioJpgApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `JpgAnyEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn jpg_any_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_jpg::editor::jpg_any::JpgAnyEditor>(semio_s_artifact_stdio_jpg::editor::jpg_any::create_jpg_any_editor())
}

/// 🏭️ Builds the instances of `JpgAnyEditor`.
pub struct JpgAnyEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for JpgAnyEditorCreate {
    type App = semio_hub_stdio_jpg_apps::StdioJpgApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_jpg::editor::jpg_any::JpgAnyEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `JpgAnyViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn jpg_any_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_jpg::viewer::jpg_any::JpgAnyViewer>(semio_s_artifact_stdio_jpg::viewer::jpg_any::create_jpg_any_viewer())
}

/// 🏭️ Builds the instances of `JpgAnyViewer`.
pub struct JpgAnyViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for JpgAnyViewerCreate {
    type App = semio_hub_stdio_jpg_apps::StdioJpgApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_jpg::viewer::jpg_any::JpgAnyViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `JpgBaselineEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn jpg_baseline_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_jpg::editor::jpg_baseline::JpgBaselineEditor>(semio_s_artifact_stdio_jpg::editor::jpg_baseline::create_jpg_baseline_editor())
}

/// 🏭️ Builds the instances of `JpgBaselineEditor`.
pub struct JpgBaselineEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for JpgBaselineEditorCreate {
    type App = semio_hub_stdio_jpg_apps::StdioJpgApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_jpg::editor::jpg_baseline::JpgBaselineEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `JpgBaselineViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn jpg_baseline_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_jpg::viewer::jpg_baseline::JpgBaselineViewer>(semio_s_artifact_stdio_jpg::viewer::jpg_baseline::create_jpg_baseline_viewer())
}

/// 🏭️ Builds the instances of `JpgBaselineViewer`.
pub struct JpgBaselineViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for JpgBaselineViewerCreate {
    type App = semio_hub_stdio_jpg_apps::StdioJpgApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_jpg::viewer::jpg_baseline::JpgBaselineViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
