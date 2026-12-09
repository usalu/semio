//! 🪪️ The registration of the apps of `StdioTiffApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `TiffAnyEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn tiff_any_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_tiff::editor::tiff_any::TiffAnyEditor>(semio_s_artifact_stdio_tiff::editor::tiff_any::create_tiff_any_editor())
}

/// 🏭️ Builds the instances of `TiffAnyEditor`.
pub struct TiffAnyEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for TiffAnyEditorCreate {
    type App = semio_hub_stdio_tiff_apps::StdioTiffApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_tiff::editor::tiff_any::TiffAnyEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `TiffAnyViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn tiff_any_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_tiff::viewer::tiff_any::TiffAnyViewer>(semio_s_artifact_stdio_tiff::viewer::tiff_any::create_tiff_any_viewer())
}

/// 🏭️ Builds the instances of `TiffAnyViewer`.
pub struct TiffAnyViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for TiffAnyViewerCreate {
    type App = semio_hub_stdio_tiff_apps::StdioTiffApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_tiff::viewer::tiff_any::TiffAnyViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `TiffBaselineEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn tiff_baseline_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_tiff::editor::tiff_baseline::TiffBaselineEditor>(semio_s_artifact_stdio_tiff::editor::tiff_baseline::create_tiff_baseline_editor())
}

/// 🏭️ Builds the instances of `TiffBaselineEditor`.
pub struct TiffBaselineEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for TiffBaselineEditorCreate {
    type App = semio_hub_stdio_tiff_apps::StdioTiffApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_tiff::editor::tiff_baseline::TiffBaselineEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `TiffBaselineViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn tiff_baseline_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_tiff::viewer::tiff_baseline::TiffBaselineViewer>(semio_s_artifact_stdio_tiff::viewer::tiff_baseline::create_tiff_baseline_viewer())
}

/// 🏭️ Builds the instances of `TiffBaselineViewer`.
pub struct TiffBaselineViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for TiffBaselineViewerCreate {
    type App = semio_hub_stdio_tiff_apps::StdioTiffApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_tiff::viewer::tiff_baseline::TiffBaselineViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
