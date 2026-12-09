//! 🪪️ The registration of the apps of `StdioSvgApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `SvgAnyEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn svg_any_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_svg::editor::svg_any::SvgAnyEditor>(semio_s_artifact_stdio_svg::editor::svg_any::create_svg_any_editor())
}

/// 🏭️ Builds the instances of `SvgAnyEditor`.
pub struct SvgAnyEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SvgAnyEditorCreate {
    type App = semio_hub_stdio_svg_apps::StdioSvgApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_svg::editor::svg_any::SvgAnyEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SvgAnyViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn svg_any_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_svg::viewer::svg_any::SvgAnyViewer>(semio_s_artifact_stdio_svg::viewer::svg_any::create_svg_any_viewer())
}

/// 🏭️ Builds the instances of `SvgAnyViewer`.
pub struct SvgAnyViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SvgAnyViewerCreate {
    type App = semio_hub_stdio_svg_apps::StdioSvgApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_svg::viewer::svg_any::SvgAnyViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `SvgBasicEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn svg_basic_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_svg::editor::svg_basic::SvgBasicEditor>(semio_s_artifact_stdio_svg::editor::svg_basic::create_svg_basic_editor())
}

/// 🏭️ Builds the instances of `SvgBasicEditor`.
pub struct SvgBasicEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SvgBasicEditorCreate {
    type App = semio_hub_stdio_svg_apps::StdioSvgApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_svg::editor::svg_basic::SvgBasicEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SvgBasicViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn svg_basic_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_svg::viewer::svg_basic::SvgBasicViewer>(semio_s_artifact_stdio_svg::viewer::svg_basic::create_svg_basic_viewer())
}

/// 🏭️ Builds the instances of `SvgBasicViewer`.
pub struct SvgBasicViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SvgBasicViewerCreate {
    type App = semio_hub_stdio_svg_apps::StdioSvgApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_svg::viewer::svg_basic::SvgBasicViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `SvgTinyEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn svg_tiny_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_svg::editor::svg_tiny::SvgTinyEditor>(semio_s_artifact_stdio_svg::editor::svg_tiny::create_svg_tiny_editor())
}

/// 🏭️ Builds the instances of `SvgTinyEditor`.
pub struct SvgTinyEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SvgTinyEditorCreate {
    type App = semio_hub_stdio_svg_apps::StdioSvgApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_svg::editor::svg_tiny::SvgTinyEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `SvgTinyViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn svg_tiny_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_svg::viewer::svg_tiny::SvgTinyViewer>(semio_s_artifact_stdio_svg::viewer::svg_tiny::create_svg_tiny_viewer())
}

/// 🏭️ Builds the instances of `SvgTinyViewer`.
pub struct SvgTinyViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for SvgTinyViewerCreate {
    type App = semio_hub_stdio_svg_apps::StdioSvgApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_svg::viewer::svg_tiny::SvgTinyViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
