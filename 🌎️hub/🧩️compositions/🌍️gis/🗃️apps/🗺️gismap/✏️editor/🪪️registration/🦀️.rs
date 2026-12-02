//! 🪪️ The registration of the GIS map editor app of the `gis` plugin: the plugin-independent half of its builder registration, compiled with the app's instance runtime in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of the GIS map editor app, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_gis_gismap::editor::gis2d::Gis2dPlayApp>(semio_s_artifact_gis_gismap::editor::gis2d::create_gis2d_app())
}

/// 🏭️ Builds the instances of the GIS map editor app.
pub struct GisMapEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for GisMapEditorCreate {
    type App = semio_hub_gis_gismap_editor::GisMapEditorApp;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_gis_gismap::editor::gis2d::Gis2dPlayApp, Self::App>(def, actor, mounted_policy, identity)
    }
}
