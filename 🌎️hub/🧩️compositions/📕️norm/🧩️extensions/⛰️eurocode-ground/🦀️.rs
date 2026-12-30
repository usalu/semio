//! ⛰️ Norm Eurocode Ground plugin — Eurocode geotechnical and seismic design (EN 1997, EN 1998).
//! 📗️ Norm Eurocode plugin — Eurocode basis of design, actions, geotechnical and seismic design (EN 1990, EN 1991, EN 1997, EN 1998).

#![allow(async_fn_in_trait)]
#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};
use semio_plugin::PluginBuilder;

//#region 🗃️Apps
semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app fleet of the Norm Eurocode Ground editor/viewer pairs; each app is instantiated once in its own crate.
    pub enum NormEurocodeGroundApps: PluginApp {
        En1997Editor(semio_hub_norm_eurocode_ground_en1997_editor::En1997EditorApp),
        En1997Viewer(semio_hub_norm_eurocode_ground_en1997_viewer::En1997ViewerApp),
        En1998Editor(semio_hub_norm_eurocode_ground_en1998_editor::En1998EditorApp),
        En1998Viewer(semio_hub_norm_eurocode_ground_en1998_viewer::En1998ViewerApp),
    }
}

/// 🪄️ Implements `From<instance>` for the fleet, so the builder takes each editor and viewer instance and routes it into the app crate that instantiates it.
macro_rules! apps_from_instance {
    ($($variant:ident($wrapper:ty): $instance:ty),+ $(,)?) => {
        $(
            impl From<$instance> for NormEurocodeGroundApps {
                fn from(app: $instance) -> Self {
                    Self::$variant(<$wrapper>::from(app))
                }
            }
        )+
    };
}

apps_from_instance! {
    En1997Editor(semio_hub_norm_eurocode_ground_en1997_editor::En1997EditorApp): VcsArtifactApp<EditorApp<semio_s_artifact_norm_en1997_editor::En1997PlayApp>>,
    En1997Viewer(semio_hub_norm_eurocode_ground_en1997_viewer::En1997ViewerApp): VcsArtifactApp<ViewerApp<semio_s_artifact_norm_en1997_viewer::En1997Viewer>>,
    En1998Editor(semio_hub_norm_eurocode_ground_en1998_editor::En1998EditorApp): VcsArtifactApp<EditorApp<semio_s_artifact_norm_en1998_editor::En1998PlayApp>>,
    En1998Viewer(semio_hub_norm_eurocode_ground_en1998_viewer::En1998ViewerApp): VcsArtifactApp<ViewerApp<semio_s_artifact_norm_en1998_viewer::En1998Viewer>>,
}
//#endregion 🗃️Apps

/// 🔌️ Builds the Norm Eurocode Ground plugin: one artifact declaration, editor/viewer pair and activation per family.
pub fn plugin() -> Result<Plugin<NormEurocodeGroundApps>, PluginAssemblyError> {
    let en1997 = semio_s_artifact_norm_en1997::declaration(semio_s_artifact_norm_en1997::definition().map_err(PluginAssemblyError::definition)?).map_err(PluginAssemblyError::definition)?;
    let en1998 = semio_s_artifact_norm_en1998::declaration(semio_s_artifact_norm_en1998::definition().map_err(PluginAssemblyError::definition)?).map_err(PluginAssemblyError::definition)?;
    PluginBuilder::<_, NormEurocodeGroundApps>::new("norm-eurocode-ground")
        .label(semio_plugin::LocalizedLabel::native("Norm Eurocode Ground and Seismic", "Norm Eurocode Baugrund und Erdbeben"))
        .version("0.1.0")
        .tags(["norm", "eurocodes"])
        .package_id("semio:norm-eurocode-ground")
        .shell_hooks(std::sync::Arc::new(semio_s_plugin_norm_app_surface::NormShellHooks))
        .artifact(en1997)
        .artifact(en1998)
        .editor::<semio_s_artifact_norm_en1997_editor::En1997PlayApp>(semio_s_artifact_norm_en1997_editor::create_en1997_app())
        .editor_mutation_roster::<semio_s_artifact_norm_en1997_editor::En1997PlayApp>()
        .viewer::<semio_s_artifact_norm_en1997_viewer::En1997Viewer>(semio_s_artifact_norm_en1997_viewer::create_en1997_viewer())
        .viewer_mutation_roster::<semio_s_artifact_norm_en1997_viewer::En1997Viewer>()
        .editor::<semio_s_artifact_norm_en1998_editor::En1998PlayApp>(semio_s_artifact_norm_en1998_editor::create_en1998_app())
        .editor_mutation_roster::<semio_s_artifact_norm_en1998_editor::En1998PlayApp>()
        .viewer::<semio_s_artifact_norm_en1998_viewer::En1998Viewer>(semio_s_artifact_norm_en1998_viewer::create_en1998_viewer())
        .viewer_mutation_roster::<semio_s_artifact_norm_en1998_viewer::En1998Viewer>()
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_norm_en1997_model::artifact_kind().id })
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_norm_en1998_model::artifact_kind().id })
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
    type Apps = super::NormEurocodeGroundApps;
    const ID: &str = "norm-eurocode-ground";
    const POLICY: semio_plugin::MountedOwnerPolicyV1 = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    include!("../../🧪️tests/🛂️descriptor/🦀️.rs");
}
