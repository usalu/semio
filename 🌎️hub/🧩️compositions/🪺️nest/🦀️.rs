//! 🔌️ Plugin root contract: typestate `Plugin::builder` registration for `nest`.

pub use semio_hub_nest_apps::NestApps;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::PluginBuilder;
use semio_plugin::{ExecutionMode, Plugin};

/// 🎟️ Nest admits a live layout whose backing can exceed one MiB. Each lifecycle phase may release
/// the same allocation size its existing capacity grant already admits.
pub const NEST_MOUNTED_OWNER_POLICY: semio_plugin::MountedOwnerPolicyV1 = {
    let mut policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    policy.preparation.maximum_release_bytes = policy.preparation.maximum_capacity_bytes;
    policy.maintenance.maximum_release_bytes = policy.maintenance.maximum_capacity_bytes;
    policy.close.maximum_release_bytes = policy.close.maximum_capacity_bytes;
    policy
};

/// 🔌️ Builds the plugin surface for host registration: one declared artifact channel per artifact,
/// and one activation per owned artifact kind read from that kind's own `artifact_kind().id`.
pub fn plugin() -> Result<Plugin<NestApps>, PluginAssemblyError> {
    let builder = PluginBuilder::<_, NestApps>::new("nest")
        .label(semio_plugin::LocalizedLabel::native("Nesting", "Verschachtelung"))
        .version("0.1.0")
        .package_id("semio:nest")
        .declare_artifact(semio_hub_nest_nest2d_registration::artifact())
        .declare_artifact(semio_hub_nest_nest3d_registration::artifact());
    let builder = semio_hub_nest_nest2d_registration::register_mutation_rosters(builder);
    semio_hub_nest_nest3d_registration::register_mutation_rosters(builder)
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_nest_2d::artifact_kind().id })
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_nest_3d::artifact_kind().id })
        .execution(ExecutionMode::Isolated)
        .requests(CapabilityRequest {
            id: CapabilityId("artifacts.write".into()),
            scope: "plugin".into(),
            reason: "persist nesting editor edits (parts, stock, rules, placements and accepted layouts) to the open document".into(),
            optional: false,
        })
        .try_build()
}
