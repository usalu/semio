//! 🔌️ Plugin root contract — typestate `Plugin::builder` registration for this owner.

pub use semio_hub_wfc_apps::WfcApps;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin};
use semio_plugin::PluginBuilder;


/// 🎟️ WFC admits a 512² bitmap pin payload whose backing can exceed one MiB. Each lifecycle
/// phase may release the same allocation size its existing capacity grant already admits.
pub const WFC_MOUNTED_OWNER_POLICY: semio_plugin::MountedOwnerPolicyV1 = {
    let mut policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    policy.preparation.maximum_release_bytes = policy.preparation.maximum_capacity_bytes;
    policy.maintenance.maximum_release_bytes = policy.maintenance.maximum_capacity_bytes;
    policy.close.maximum_release_bytes = policy.close.maximum_capacity_bytes;
    policy
};

/// 💡️ Installs the five resumable solve jobs on the production action bus. Every artifact owns its
/// `semio.infer` factory (`s.wfc.<ident>.solve`). The bitmap declaration also installs its retained
/// cold executable under the same published inference identity.
fn register_inference_factories() -> Result<(), PluginAssemblyError> {
    let bus = ActionBus::production();
    semio_s_artifact_wfc_bitmap::host::inferences::register_bitmap_inference_factory(&bus).map_err(|error| PluginAssemblyError::new("bitmap-inference-factory", error.to_string()))?;
    semio_s_artifact_wfc_grid2d::host::inferences::register_grid2d_inference_factory(&bus).map_err(|error| PluginAssemblyError::new("grid2d-inference-factory", error.to_string()))?;
    semio_s_artifact_wfc_2d::host::inferences::register_wfc2d_inference_factory(&bus).map_err(|error| PluginAssemblyError::new("wfc2d-inference-factory", error.to_string()))?;
    semio_s_artifact_wfc_grid3d::host::inferences::register_grid3d_inference_factory(&bus).map_err(|error| PluginAssemblyError::new("grid3d-inference-factory", error.to_string()))?;
    semio_s_artifact_wfc_3d::host::inferences::register_wfc3d_inference_factory(&bus).map_err(|error| PluginAssemblyError::new("wfc3d-inference-factory", error.to_string()))?;
    Ok(())
}

/// 🔌️ Builds the plugin surface for host registration. One `.declare_artifact(…)` channel per
/// artifact (bitmap, grid2d, wfc2d, grid3d, wfc3d), each built by its own artifact engine over the
/// shared `semio-hub-wfc-engine` solver, and one activation per owned artifact kind read live
/// from that kind's own `artifact_kind().id`.
pub fn plugin() -> Result<Plugin<WfcApps>, PluginAssemblyError> {
    register_inference_factories()?;
    let builder = PluginBuilder::<_, WfcApps>::new("wfc")
        .label(semio_plugin::LocalizedLabel::native("WFC", "WFC"))
        .version("0.1.0")
        .package_id("semio:wfc")
        .tags(["3d-artifacts"])
        .routed_inference(semio_s_artifact_wfc_bitmap::host::inferences::bitmap_inference_metadata())
        .routed_inference(semio_s_artifact_wfc_grid2d::host::inferences::grid2d_inference_metadata())
        .routed_inference(semio_s_artifact_wfc_2d::host::inferences::wfc2d_inference_metadata())
        .routed_inference(semio_s_artifact_wfc_grid3d::host::inferences::grid3d_inference_metadata())
        .routed_inference(semio_s_artifact_wfc_3d::host::inferences::wfc3d_inference_metadata())
        .declare_artifact(semio_hub_wfc_bitmap_registration::artifact())
        .declare_artifact(semio_hub_wfc_grid2d_registration::artifact())
        .declare_artifact(semio_hub_wfc_wfc2d_registration::artifact())
        .declare_artifact(semio_hub_wfc_grid3d_registration::artifact())
        .declare_artifact(semio_hub_wfc_wfc3d_registration::artifact());
    let builder = semio_hub_wfc_bitmap_registration::register_mutation_rosters(builder);
    let builder = semio_hub_wfc_grid2d_registration::register_mutation_rosters(builder);
    let builder = semio_hub_wfc_wfc2d_registration::register_mutation_rosters(builder);
    let builder = semio_hub_wfc_grid3d_registration::register_mutation_rosters(builder);
    let builder = semio_hub_wfc_wfc3d_registration::register_mutation_rosters(builder);
    builder
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_wfc_bitmap::artifact_kind().id })
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_wfc_grid2d::artifact_kind().id })
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_wfc_2d::artifact_kind().id })
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_wfc_grid3d::artifact_kind().id })
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_wfc_3d::artifact_kind().id })
        .execution(ExecutionMode::Isolated)
        .requests(CapabilityRequest {
            id: CapabilityId("artifacts.write".into()),
            scope: "plugin".into(),
            reason: "persist bitmap/grid2d/wfc2d/grid3d/wfc3d editor edits (tile authoring, adjacency rules, pins, masks and solve commits) to the open document".into(),
            optional: false,
        })
        .try_build()
}

//#region 🔖️SurfaceTests
#[cfg(test)]
#[path = "🧪️tests/🔬️surface/🦀️.rs"]
mod surface_tests;
//#endregion 🔖️SurfaceTests


#[cfg(test)]
#[path = "🧪️tests/🎟️mounted-owner-policy/🦀️.rs"]
mod mounted_owner_policy_tests;
