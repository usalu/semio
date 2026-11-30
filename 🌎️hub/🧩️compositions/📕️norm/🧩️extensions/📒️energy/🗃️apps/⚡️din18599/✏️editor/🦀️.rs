//! ✏️ The Din18599 editor app of the `norm-energy` plugin: the one instantiation of the instance runtime for [`semio_s_artifact_norm_din18599_editor::Din18599PlayApp`], compiled here once so the plugin crate only delegates to it.

#![allow(async_fn_in_trait)]
#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::PluginApp;

semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app of the Din18599 editor.
    pub enum Din18599EditorApp: PluginApp {
        App(VcsArtifactApp<EditorApp<semio_s_artifact_norm_din18599_editor::Din18599PlayApp>, <semio_s_artifact_norm_din18599_editor::Din18599PlayApp as semio_plugin::ArtifactEditor>::Members>),
    }
}

impl semio_plugin::plugin_app_close_prelude::AppCreate for Din18599EditorApp {
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_norm_din18599_editor::Din18599PlayApp, Self>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of the Din18599 app: compiled here with its instance runtime, so the plugin crate only adds it through [`semio_plugin::PluginBuilder::registered`].
pub fn registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_norm_din18599_editor::Din18599PlayApp>(semio_s_artifact_norm_din18599_editor::create_din18599_app())
}
