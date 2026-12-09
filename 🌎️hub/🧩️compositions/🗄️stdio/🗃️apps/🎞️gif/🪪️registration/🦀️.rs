//! 🪪️ The registration of the apps of `StdioGifApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `Gif87aEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn gif87a_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_gif::editor::gif_87a::Gif87aEditor>(semio_s_artifact_stdio_gif::editor::gif_87a::create_gif_87a_editor())
}

/// 🏭️ Builds the instances of `Gif87aEditor`.
pub struct Gif87aEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for Gif87aEditorCreate {
    type App = semio_hub_stdio_gif_apps::StdioGifApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_gif::editor::gif_87a::Gif87aEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `Gif87aViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn gif87a_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_gif::viewer::gif_87a::Gif87aViewer>(semio_s_artifact_stdio_gif::viewer::gif_87a::create_gif_87a_viewer())
}

/// 🏭️ Builds the instances of `Gif87aViewer`.
pub struct Gif87aViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for Gif87aViewerCreate {
    type App = semio_hub_stdio_gif_apps::StdioGifApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_gif::viewer::gif_87a::Gif87aViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `Gif89aEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn gif89a_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_gif::editor::gif_89a::Gif89aEditor>(semio_s_artifact_stdio_gif::editor::gif_89a::create_gif_89a_editor())
}

/// 🏭️ Builds the instances of `Gif89aEditor`.
pub struct Gif89aEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for Gif89aEditorCreate {
    type App = semio_hub_stdio_gif_apps::StdioGifApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_gif::editor::gif_89a::Gif89aEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `Gif89aViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn gif89a_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_gif::viewer::gif_89a::Gif89aViewer>(semio_s_artifact_stdio_gif::viewer::gif_89a::create_gif_89a_viewer())
}

/// 🏭️ Builds the instances of `Gif89aViewer`.
pub struct Gif89aViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for Gif89aViewerCreate {
    type App = semio_hub_stdio_gif_apps::StdioGifApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_gif::viewer::gif_89a::Gif89aViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
