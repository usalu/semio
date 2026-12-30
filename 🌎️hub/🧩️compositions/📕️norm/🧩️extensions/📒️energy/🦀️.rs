//! 📒️ Norm Energy plugin — thermal protection, indoor environment and energy performance of buildings (DIN 4108, DIN EN 16798, DIN V 18599).

#![allow(async_fn_in_trait)]
#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};
use semio_plugin::PluginBuilder;

/// 🌡️ Funds the retained climate-table constructor within the original caller's maintenance grant.
pub const MOUNTED_POLICY: semio_plugin::MountedOwnerPolicyV1 = {
    let mut policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    policy.maintenance.maximum_copy_bytes = 256 * 1024;
    policy
};

//#region 🗃️Apps
semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app fleet of the Norm Energy editor/viewer pairs; each app is instantiated once in its own crate.
    pub enum NormEnergyApps: PluginApp {
        Din18599Editor(semio_hub_norm_energy_din18599_editor::Din18599EditorApp),
        Din18599Viewer(semio_hub_norm_energy_din18599_viewer::Din18599ViewerApp),
        Din4108Editor(semio_hub_norm_energy_din4108_editor::Din4108EditorApp),
        Din4108Viewer(semio_hub_norm_energy_din4108_viewer::Din4108ViewerApp),
        Din16798Editor(semio_hub_norm_energy_din16798_editor::Din16798EditorApp),
        Din16798Viewer(semio_hub_norm_energy_din16798_viewer::Din16798ViewerApp),
    }
}

/// 🪄️ Implements `From<instance>` for the fleet, so the builder takes each editor and viewer instance and routes it into the app crate that instantiates it.
macro_rules! apps_from_instance {
    ($($variant:ident($wrapper:ty): $instance:ty),+ $(,)?) => {
        $(
            impl From<$instance> for NormEnergyApps {
                fn from(app: $instance) -> Self {
                    Self::$variant(<$wrapper>::from(app))
                }
            }
        )+
    };
}

apps_from_instance! {
    Din4108Editor(semio_hub_norm_energy_din4108_editor::Din4108EditorApp): VcsArtifactApp<EditorApp<semio_s_artifact_norm_din4108_editor::Din4108PlayApp>>,
    Din4108Viewer(semio_hub_norm_energy_din4108_viewer::Din4108ViewerApp): VcsArtifactApp<ViewerApp<semio_s_artifact_norm_din4108_viewer::Din4108Viewer>>,
    Din16798Editor(semio_hub_norm_energy_din16798_editor::Din16798EditorApp): VcsArtifactApp<EditorApp<semio_s_artifact_norm_din16798_editor::Din16798PlayApp>>,
    Din16798Viewer(semio_hub_norm_energy_din16798_viewer::Din16798ViewerApp): VcsArtifactApp<ViewerApp<semio_s_artifact_norm_din16798_viewer::Din16798Viewer>>,
}
//#endregion 🗃️Apps

/// 🔌️ Builds the Norm Energy plugin: one artifact declaration, editor/viewer pair and activation per family.
pub fn plugin() -> Result<Plugin<NormEnergyApps>, PluginAssemblyError> {
    let din18599 = semio_s_artifact_norm_din18599::declaration(semio_s_artifact_norm_din18599::definition().map_err(PluginAssemblyError::definition)?).map_err(PluginAssemblyError::definition)?;
    let din4108 = semio_s_artifact_norm_din4108::declaration(semio_s_artifact_norm_din4108::definition().map_err(PluginAssemblyError::definition)?).map_err(PluginAssemblyError::definition)?;
    let din16798 = semio_s_artifact_norm_din16798::declaration(semio_s_artifact_norm_din16798::definition().map_err(PluginAssemblyError::definition)?).map_err(PluginAssemblyError::definition)?;
    PluginBuilder::<_, NormEnergyApps>::new("norm-energy")
        .label(semio_plugin::LocalizedLabel::native("Norm Energy", "Norm Energie"))
        .version("0.1.0")
        .tags(["norm", "building-energy"])
        .package_id("semio:norm-energy")
        .shell_hooks(std::sync::Arc::new(semio_s_plugin_norm_app_surface::NormShellHooks))
        .artifact(din18599)
        .artifact(din4108)
        .artifact(din16798)
        .registered::<semio_hub_norm_energy_din18599_editor_registration::Din18599EditorCreate>(semio_hub_norm_energy_din18599_editor_registration::registration())
        .editor_mutation_roster::<semio_s_artifact_norm_din18599_editor::Din18599PlayApp>()
        .registered::<semio_hub_norm_energy_din18599_viewer_registration::Din18599ViewerCreate>(semio_hub_norm_energy_din18599_viewer_registration::registration())
        .viewer_mutation_roster::<semio_s_artifact_norm_din18599_viewer::Din18599Viewer>()
        .editor::<semio_s_artifact_norm_din4108_editor::Din4108PlayApp>(semio_s_artifact_norm_din4108_editor::create_din4108_app())
        .editor_mutation_roster::<semio_s_artifact_norm_din4108_editor::Din4108PlayApp>()
        .viewer::<semio_s_artifact_norm_din4108_viewer::Din4108Viewer>(semio_s_artifact_norm_din4108_viewer::create_din4108_viewer())
        .viewer_mutation_roster::<semio_s_artifact_norm_din4108_viewer::Din4108Viewer>()
        .editor::<semio_s_artifact_norm_din16798_editor::Din16798PlayApp>(semio_s_artifact_norm_din16798_editor::create_din16798_app())
        .editor_mutation_roster::<semio_s_artifact_norm_din16798_editor::Din16798PlayApp>()
        .viewer::<semio_s_artifact_norm_din16798_viewer::Din16798Viewer>(semio_s_artifact_norm_din16798_viewer::create_din16798_viewer())
        .viewer_mutation_roster::<semio_s_artifact_norm_din16798_viewer::Din16798Viewer>()
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_norm_din18599_model::artifact_kind().id })
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_norm_din4108_model::artifact_kind().id })
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_norm_din16798_model::artifact_kind().id })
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

#[cfg(test)]
#[path = "../../🧪️tests/🧩️composition/🦀️.rs"]
mod composition_tests;

#[cfg(test)]
mod descriptor_tests {
    type Apps = super::NormEnergyApps;
    const ID: &str = "norm-energy";
    const POLICY: semio_plugin::MountedOwnerPolicyV1 = super::MOUNTED_POLICY;
    include!("../../🧪️tests/🛂️descriptor/🦀️.rs");
}
