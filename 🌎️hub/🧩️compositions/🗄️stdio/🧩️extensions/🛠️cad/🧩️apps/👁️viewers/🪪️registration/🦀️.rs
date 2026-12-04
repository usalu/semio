//! 🪪️ The registration of the apps of `StdioCadViewerApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The viewer registration of `StepAnyViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn step_any_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_step_base_editor::viewer::step_any::StepAnyViewer>(semio_s_artifact_stdio_step_base_editor::viewer::step_any::create_step_any_viewer())
}

/// 🏭️ Builds the instances of `StepAnyViewer`.
pub struct StepAnyViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StepAnyViewerCreate {
    type App = semio_hub_stdio_cad_viewers::StdioCadViewerApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_step_base_editor::viewer::step_any::StepAnyViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `StepCc1Viewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn step_cc1_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_step_cc1_editor::viewer::step_cc1::StepCc1Viewer>(semio_s_artifact_stdio_step_cc1_editor::viewer::step_cc1::create_step_cc1_viewer())
}

/// 🏭️ Builds the instances of `StepCc1Viewer`.
pub struct StepCc1ViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StepCc1ViewerCreate {
    type App = semio_hub_stdio_cad_viewers::StdioCadViewerApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_step_cc1_editor::viewer::step_cc1::StepCc1Viewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `StepCc2Viewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn step_cc2_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_step_cc2_editor::viewer::step_cc2::StepCc2Viewer>(semio_s_artifact_stdio_step_cc2_editor::viewer::step_cc2::create_step_cc2_viewer())
}

/// 🏭️ Builds the instances of `StepCc2Viewer`.
pub struct StepCc2ViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StepCc2ViewerCreate {
    type App = semio_hub_stdio_cad_viewers::StdioCadViewerApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_step_cc2_editor::viewer::step_cc2::StepCc2Viewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `StepCc3Viewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn step_cc3_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_step_cc3_editor::viewer::step_cc3::StepCc3Viewer>(semio_s_artifact_stdio_step_cc3_editor::viewer::step_cc3::create_step_cc3_viewer())
}

/// 🏭️ Builds the instances of `StepCc3Viewer`.
pub struct StepCc3ViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StepCc3ViewerCreate {
    type App = semio_hub_stdio_cad_viewers::StdioCadViewerApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_step_cc3_editor::viewer::step_cc3::StepCc3Viewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `StepCc4Viewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn step_cc4_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_step_cc4_editor::viewer::step_cc4::StepCc4Viewer>(semio_s_artifact_stdio_step_cc4_editor::viewer::step_cc4::create_step_cc4_viewer())
}

/// 🏭️ Builds the instances of `StepCc4Viewer`.
pub struct StepCc4ViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StepCc4ViewerCreate {
    type App = semio_hub_stdio_cad_viewers::StdioCadViewerApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_step_cc4_editor::viewer::step_cc4::StepCc4Viewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `StepCc5Viewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn step_cc5_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_step_cc5_editor::viewer::step_cc5::StepCc5Viewer>(semio_s_artifact_stdio_step_cc5_editor::viewer::step_cc5::create_step_cc5_viewer())
}

/// 🏭️ Builds the instances of `StepCc5Viewer`.
pub struct StepCc5ViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StepCc5ViewerCreate {
    type App = semio_hub_stdio_cad_viewers::StdioCadViewerApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_step_cc5_editor::viewer::step_cc5::StepCc5Viewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `StepCc6Viewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn step_cc6_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_step_cc6_editor::viewer::step_cc6::StepCc6Viewer>(semio_s_artifact_stdio_step_cc6_editor::viewer::step_cc6::create_step_cc6_viewer())
}

/// 🏭️ Builds the instances of `StepCc6Viewer`.
pub struct StepCc6ViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StepCc6ViewerCreate {
    type App = semio_hub_stdio_cad_viewers::StdioCadViewerApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_step_cc6_editor::viewer::step_cc6::StepCc6Viewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `DxfAnyViewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn dxf_any_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_dxf::viewer::dxf::DxfAnyViewer>(semio_s_artifact_stdio_dxf::viewer::dxf::create_dxf_any_viewer())
}

/// 🏭️ Builds the instances of `DxfAnyViewer`.
pub struct DxfAnyViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for DxfAnyViewerCreate {
    type App = semio_hub_stdio_cad_viewers::StdioCadViewerApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_dxf::viewer::dxf::DxfAnyViewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `DwgAc1018Viewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn dwg_ac1018_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_dwg_editor_ac1018::viewer::dwg_ac1018::DwgAc1018Viewer>(semio_s_artifact_stdio_dwg_editor_ac1018::viewer::dwg_ac1018::create_dwg_ac1018_viewer())
}

/// 🏭️ Builds the instances of `DwgAc1018Viewer`.
pub struct DwgAc1018ViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for DwgAc1018ViewerCreate {
    type App = semio_hub_stdio_cad_viewers::StdioCadViewerApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_dwg_editor_ac1018::viewer::dwg_ac1018::DwgAc1018Viewer, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The viewer registration of `DwgAc1024Viewer`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn dwg_ac1024_viewer_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::viewer_registration::<semio_s_artifact_stdio_dwg_editor::viewer::dwg_ac1024::DwgAc1024Viewer>(semio_s_artifact_stdio_dwg_editor::viewer::dwg_ac1024::create_dwg_ac1024_viewer())
}

/// 🏭️ Builds the instances of `DwgAc1024Viewer`.
pub struct DwgAc1024ViewerCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for DwgAc1024ViewerCreate {
    type App = semio_hub_stdio_cad_viewers::StdioCadViewerApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::viewer_instance::<semio_s_artifact_stdio_dwg_editor::viewer::dwg_ac1024::DwgAc1024Viewer, Self::App>(def, actor, mounted_policy, identity)
    }
}
