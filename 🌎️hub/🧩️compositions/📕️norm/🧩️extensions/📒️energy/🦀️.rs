//! 📒️ Norm Energy plugin — building energy performance assessment (DIN V 18599), composed with semio members.

#![allow(async_fn_in_trait)]
#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};
use semio_plugin::PluginBuilder;

//#region 🗃️Apps
semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app fleet of the Norm Energy editor/viewer pairs; each app is instantiated once in its own crate.
    pub enum NormEnergyApps: PluginApp {
        Din18599Editor(semio_hub_norm_energy_din18599_editor::Din18599EditorApp),
        Din18599Viewer(semio_hub_norm_energy_din18599_viewer::Din18599ViewerApp),
    }
}
//#endregion 🗃️Apps

/// 🔌️ Builds the Norm Energy plugin: one artifact declaration, editor/viewer pair and activation per family,
/// split from `norm` so each component stays below the wasm function-count limit.
pub fn plugin() -> Result<Plugin<NormEnergyApps>, PluginAssemblyError> {
    let din18599 = semio_s_artifact_norm_din18599::declaration(semio_s_artifact_norm_din18599::definition().map_err(PluginAssemblyError::definition)?).map_err(PluginAssemblyError::definition)?;
    PluginBuilder::<_, NormEnergyApps>::new("norm-energy")
        .label(semio_plugin::LocalizedLabel::native("Norm Energy", "Norm Energie"))
        .version("0.1.0")
        .package_id("semio:norm-energy")
        .shell_hooks(std::sync::Arc::new(semio_s_plugin_norm_app_surface::NormShellHooks))
        .artifact(din18599)
        .registered::<semio_hub_norm_energy_din18599_editor_registration::Din18599EditorCreate>(semio_hub_norm_energy_din18599_editor_registration::registration())
        .editor_mutation_roster::<semio_s_artifact_norm_din18599_editor::Din18599PlayApp>()
        .registered::<semio_hub_norm_energy_din18599_viewer_registration::Din18599ViewerCreate>(semio_hub_norm_energy_din18599_viewer_registration::registration())
        .viewer_mutation_roster::<semio_s_artifact_norm_din18599_viewer::Din18599Viewer>()
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_norm_din18599_model::artifact_kind().id })
        .execution(ExecutionMode::Isolated)
        .requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist norm family edits to the open document".into(), optional: false })
        .try_build()
}

//#region 🧪️SurfaceTests
#[cfg(test)]
#[path = "🧪️tests/🔬️surface/🦀️.rs"]
mod surface_tests;
#[cfg(test)]
#[path = "🧪️tests/🎯️action-args/🦀️.rs"]
mod action_args_tests;
//#endregion 🧪️SurfaceTests
