//! 🪪️ The registration of the Din18599 viewer app of the `norm-energy` plugin: the plugin-independent half of its builder registration, compiled with the app's instance runtime in its own unit, apart from the app's dispatch enum.

/// 🧳️ The viewer registration of the Din18599 app, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_norm_din18599_viewer::Din18599Viewer>(semio_s_artifact_norm_din18599_viewer::create_din18599_viewer())
}

/// 🏭️ Builds the instances of the Din18599 viewer app.
pub struct Din18599ViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for Din18599ViewerCreate {
    type App = semio_hub_norm_energy_din18599_viewer::Din18599ViewerApp;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_norm_din18599_viewer::Din18599Viewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
