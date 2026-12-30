//! 📇️ Norm Product Data plugin — building-services product catalogues (ISO 16757, VDI 3805).

#![allow(async_fn_in_trait)]
#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};
use semio_plugin::PluginBuilder;

//#region 🗃️Apps
semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app fleet of the Norm Product Data editor/viewer pairs; each app is instantiated once in its own crate.
    pub enum NormProductDataApps: PluginApp {
        Iso16757Editor(semio_hub_norm_product_data_iso16757_editor::Iso16757EditorApp),
        Iso16757Viewer(semio_hub_norm_product_data_iso16757_viewer::Iso16757ViewerApp),
        Vdi3805Editor(semio_hub_norm_product_data_vdi3805_editor::Vdi3805EditorApp),
        Vdi3805Viewer(semio_hub_norm_product_data_vdi3805_viewer::Vdi3805ViewerApp),
    }
}

/// 🪄️ Implements `From<instance>` for the fleet, so the builder takes each editor and viewer instance and routes it into the app crate that instantiates it.
macro_rules! apps_from_instance {
    ($($variant:ident($wrapper:ty): $instance:ty),+ $(,)?) => {
        $(
            impl From<$instance> for NormProductDataApps {
                fn from(app: $instance) -> Self {
                    Self::$variant(<$wrapper>::from(app))
                }
            }
        )+
    };
}

apps_from_instance! {
    Iso16757Editor(semio_hub_norm_product_data_iso16757_editor::Iso16757EditorApp): VcsArtifactApp<EditorApp<semio_s_artifact_norm_iso16757_editor::Iso16757PlayApp>>,
    Iso16757Viewer(semio_hub_norm_product_data_iso16757_viewer::Iso16757ViewerApp): VcsArtifactApp<ViewerApp<semio_s_artifact_norm_iso16757_viewer::Iso16757Viewer>>,
    Vdi3805Editor(semio_hub_norm_product_data_vdi3805_editor::Vdi3805EditorApp): VcsArtifactApp<EditorApp<semio_s_artifact_norm_vdi3805_editor::Vdi3805PlayApp>>,
    Vdi3805Viewer(semio_hub_norm_product_data_vdi3805_viewer::Vdi3805ViewerApp): VcsArtifactApp<ViewerApp<semio_s_artifact_norm_vdi3805_viewer::Vdi3805Viewer>>,
}
//#endregion 🗃️Apps

/// 🔌️ Builds the Norm Product Data plugin: one artifact declaration, editor/viewer pair and activation per family.
pub fn plugin() -> Result<Plugin<NormProductDataApps>, PluginAssemblyError> {
    let iso16757 = semio_s_artifact_norm_iso16757::declaration(semio_s_artifact_norm_iso16757_model::definition().map_err(PluginAssemblyError::definition)?).map_err(PluginAssemblyError::definition)?;
    let vdi3805 = semio_s_artifact_norm_vdi3805::declaration(semio_s_artifact_norm_vdi3805::definition().map_err(PluginAssemblyError::definition)?).map_err(PluginAssemblyError::definition)?;
    PluginBuilder::<_, NormProductDataApps>::new("norm-product-data")
        .label(semio_plugin::LocalizedLabel::native("Norm Product Data", "Norm Produktdaten"))
        .version("0.1.0")
        .tags(["norm", "product-data"])
        .package_id("semio:norm-product-data")
        .shell_hooks(std::sync::Arc::new(semio_s_plugin_norm_app_surface::NormShellHooks))
        .artifact(iso16757)
        .artifact(vdi3805)
        .editor::<semio_s_artifact_norm_iso16757_editor::Iso16757PlayApp>(semio_s_artifact_norm_iso16757_editor::create_iso16757_app())
        .editor_mutation_roster::<semio_s_artifact_norm_iso16757_editor::Iso16757PlayApp>()
        .viewer::<semio_s_artifact_norm_iso16757_viewer::Iso16757Viewer>(semio_s_artifact_norm_iso16757_viewer::create_iso16757_viewer())
        .viewer_mutation_roster::<semio_s_artifact_norm_iso16757_viewer::Iso16757Viewer>()
        .editor::<semio_s_artifact_norm_vdi3805_editor::Vdi3805PlayApp>(semio_s_artifact_norm_vdi3805_editor::create_vdi3805_app())
        .editor_mutation_roster::<semio_s_artifact_norm_vdi3805_editor::Vdi3805PlayApp>()
        .viewer::<semio_s_artifact_norm_vdi3805_viewer::Vdi3805Viewer>(semio_s_artifact_norm_vdi3805_viewer::create_vdi3805_viewer())
        .viewer_mutation_roster::<semio_s_artifact_norm_vdi3805_viewer::Vdi3805Viewer>()
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_norm_iso16757_model::artifact_kind().id })
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_norm_vdi3805_model::artifact_kind().id })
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
    type Apps = super::NormProductDataApps;
    const ID: &str = "norm-product-data";
    const POLICY: semio_plugin::MountedOwnerPolicyV1 = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    include!("../../🧪️tests/🛂️descriptor/🦀️.rs");
}
