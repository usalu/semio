//! 🪪️ The registration of the apps of `StdioCadEditorApps`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The editor registration of `StepAnyEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn step_any_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_step_base_editor::editor::step_any::StepAnyEditor>(semio_s_artifact_stdio_step_base_editor::editor::step_any::create_step_any_editor())
}

/// 🏭️ Builds the instances of `StepAnyEditor`.
pub struct StepAnyEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StepAnyEditorCreate {
    type App = semio_hub_stdio_cad_editors::StdioCadEditorApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_step_base_editor::editor::step_any::StepAnyEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `StepCc1Editor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn step_cc1_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_step_cc1_editor::editor::step_cc1::StepCc1Editor>(semio_s_artifact_stdio_step_cc1_editor::editor::step_cc1::create_step_cc1_editor())
}

/// 🏭️ Builds the instances of `StepCc1Editor`.
pub struct StepCc1EditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StepCc1EditorCreate {
    type App = semio_hub_stdio_cad_editors::StdioCadEditorApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_step_cc1_editor::editor::step_cc1::StepCc1Editor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `StepCc2Editor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn step_cc2_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_step_cc2_editor::editor::step_cc2::StepCc2Editor>(semio_s_artifact_stdio_step_cc2_editor::editor::step_cc2::create_step_cc2_editor())
}

/// 🏭️ Builds the instances of `StepCc2Editor`.
pub struct StepCc2EditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StepCc2EditorCreate {
    type App = semio_hub_stdio_cad_editors::StdioCadEditorApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_step_cc2_editor::editor::step_cc2::StepCc2Editor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `StepCc3Editor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn step_cc3_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_step_cc3_editor::editor::step_cc3::StepCc3Editor>(semio_s_artifact_stdio_step_cc3_editor::editor::step_cc3::create_step_cc3_editor())
}

/// 🏭️ Builds the instances of `StepCc3Editor`.
pub struct StepCc3EditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StepCc3EditorCreate {
    type App = semio_hub_stdio_cad_editors::StdioCadEditorApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_step_cc3_editor::editor::step_cc3::StepCc3Editor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `StepCc4Editor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn step_cc4_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_step_cc4_editor::editor::step_cc4::StepCc4Editor>(semio_s_artifact_stdio_step_cc4_editor::editor::step_cc4::create_step_cc4_editor())
}

/// 🏭️ Builds the instances of `StepCc4Editor`.
pub struct StepCc4EditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StepCc4EditorCreate {
    type App = semio_hub_stdio_cad_editors::StdioCadEditorApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_step_cc4_editor::editor::step_cc4::StepCc4Editor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `StepCc5Editor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn step_cc5_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_step_cc5_editor::editor::step_cc5::StepCc5Editor>(semio_s_artifact_stdio_step_cc5_editor::editor::step_cc5::create_step_cc5_editor())
}

/// 🏭️ Builds the instances of `StepCc5Editor`.
pub struct StepCc5EditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StepCc5EditorCreate {
    type App = semio_hub_stdio_cad_editors::StdioCadEditorApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_step_cc5_editor::editor::step_cc5::StepCc5Editor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `StepCc6Editor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn step_cc6_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_step_cc6_editor::editor::step_cc6::StepCc6Editor>(semio_s_artifact_stdio_step_cc6_editor::editor::step_cc6::create_step_cc6_editor())
}

/// 🏭️ Builds the instances of `StepCc6Editor`.
pub struct StepCc6EditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for StepCc6EditorCreate {
    type App = semio_hub_stdio_cad_editors::StdioCadEditorApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_step_cc6_editor::editor::step_cc6::StepCc6Editor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `DxfAnyEditor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn dxf_any_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_dxf::editor::dxf::DxfAnyEditor>(semio_s_artifact_stdio_dxf::editor::dxf::create_dxf_any_editor())
}

/// 🏭️ Builds the instances of `DxfAnyEditor`.
pub struct DxfAnyEditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for DxfAnyEditorCreate {
    type App = semio_hub_stdio_cad_editors::StdioCadEditorApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_dxf::editor::dxf::DxfAnyEditor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `DwgAc1018Editor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn dwg_ac1018_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_dwg_editor_ac1018::editor::dwg_ac1018::DwgAc1018Editor>(semio_s_artifact_stdio_dwg_editor_ac1018::editor::dwg_ac1018::create_dwg_ac1018_editor())
}

/// 🏭️ Builds the instances of `DwgAc1018Editor`.
pub struct DwgAc1018EditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for DwgAc1018EditorCreate {
    type App = semio_hub_stdio_cad_editors::StdioCadEditorApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_dwg_editor_ac1018::editor::dwg_ac1018::DwgAc1018Editor, Self::App>(def, actor, mounted_policy, identity)
    }
}

/// 🧳️ The editor registration of `DwgAc1024Editor`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn dwg_ac1024_editor_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {
    semio_plugin::plugin_app_close_prelude::editor_registration::<semio_s_artifact_stdio_dwg_editor::editor::dwg_ac1024::DwgAc1024Editor>(semio_s_artifact_stdio_dwg_editor::editor::dwg_ac1024::create_dwg_ac1024_editor())
}

/// 🏭️ Builds the instances of `DwgAc1024Editor`.
pub struct DwgAc1024EditorCreate;

impl semio_plugin::plugin_app_close_prelude::AppCreate for DwgAc1024EditorCreate {
    type App = semio_hub_stdio_cad_editors::StdioCadEditorApps;
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {
        semio_plugin::plugin_app_close_prelude::editor_instance::<semio_s_artifact_stdio_dwg_editor::editor::dwg_ac1024::DwgAc1024Editor, Self::App>(def, actor, mounted_policy, identity)
    }
}
