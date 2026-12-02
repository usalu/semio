//! 🪪️ The registration of the apps of `StdioHtmlViewerApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The viewer registration of `HtmlViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn html_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_html::viewer::html::HtmlViewer>(semio_s_artifact_stdio_html::viewer::html::create_html_viewer())
}

/// 🏭️ Builds the instances of `HtmlViewer`.
pub struct HtmlViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for HtmlViewerCreate {
    type App = semio_hub_stdio_html_viewer_apps::StdioHtmlViewerApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_html::viewer::html::HtmlViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
