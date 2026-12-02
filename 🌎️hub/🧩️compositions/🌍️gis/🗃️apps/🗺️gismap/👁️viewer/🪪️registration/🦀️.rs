//! 🪪️ The registration of the GIS map viewer app of the `gis` plugin: the plugin-independent half of its builder registration, compiled with the app's instance runtime in its own unit, apart from the app's dispatch enum.

/// 🧳️ The viewer registration of the GIS map viewer app, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_gis_gismap::viewer::gismap::GisMapViewer>(semio_s_artifact_gis_gismap::viewer::gismap::create_gismap_viewer())
}

/// 🏭️ Builds the instances of the GIS map viewer app.
pub struct GisMapViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for GisMapViewerCreate {
    type App = semio_hub_gis_gismap_viewer::GisMapViewerApp;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_gis_gismap::viewer::gismap::GisMapViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
