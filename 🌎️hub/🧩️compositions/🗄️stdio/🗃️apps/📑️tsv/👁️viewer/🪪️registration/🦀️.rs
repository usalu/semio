//! 🪪️ The registration of the apps of `StdioTsvViewerApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The viewer registration of `TsvViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn tsv_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_tsv::viewer::tsv::TsvViewer>(semio_s_artifact_stdio_tsv::viewer::tsv::create_tsv_viewer())
}

/// 🏭️ Builds the instances of `TsvViewer`.
pub struct TsvViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for TsvViewerCreate {
    type App = semio_hub_stdio_tsv_viewer_apps::StdioTsvViewerApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_tsv::viewer::tsv::TsvViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
