//! 🪪️ The registration of the GIS terrain viewer app of the `gis` plugin: the plugin-independent half of its builder registration, compiled with the app's instance runtime in its own unit, apart from the app's dispatch enum.

/// 🧳️ The viewer registration of the GIS terrain viewer app, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_gis_gisterrain::viewer::gisterrain::GisTerrainViewer>(semio_s_artifact_gis_gisterrain::viewer::gisterrain::create_gisterrain_viewer())
}

/// 🏭️ Builds the instances of the GIS terrain viewer app.
pub struct GisTerrainViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for GisTerrainViewerCreate {
    type App = semio_hub_gis_gisterrain_viewer::GisTerrainViewerApp;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_gis_gisterrain::viewer::gisterrain::GisTerrainViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
