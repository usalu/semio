//! 📙️ Norm Eurocode Materials plugin — Eurocode timber, masonry and aluminium structures (EN 1995, EN 1996, EN 1999).

#![allow(async_fn_in_trait)]
#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp, PluginAssemblyError};
use semio_plugin::PluginBuilder;

//#region 🗃️Apps
semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app fleet of the Norm Eurocode Materials editor/viewer pairs; each app is instantiated once in its own crate.
    pub enum NormEurocodeMaterialsApps: PluginApp {
        En1995Editor(semio_hub_norm_eurocode_materials_en1995_editor::En1995EditorApp),
        En1995Viewer(semio_hub_norm_eurocode_materials_en1995_viewer::En1995ViewerApp),
        En1996Editor(semio_hub_norm_eurocode_materials_en1996_editor::En1996EditorApp),
        En1996Viewer(semio_hub_norm_eurocode_materials_en1996_viewer::En1996ViewerApp),
        En1999Editor(semio_hub_norm_eurocode_materials_en1999_editor::En1999EditorApp),
        En1999Viewer(semio_hub_norm_eurocode_materials_en1999_viewer::En1999ViewerApp),
    }
}

/// 🪄️ Implements `From<instance>` for the fleet, so the builder takes each editor and viewer instance and routes it into the app crate that instantiates it.
macro_rules! apps_from_instance {
    ($($variant:ident($wrapper:ty): $instance:ty),+ $(,)?) => {
        $(
            impl From<$instance> for NormEurocodeMaterialsApps {
                fn from(app: $instance) -> Self {
                    Self::$variant(<$wrapper>::from(app))
                }
            }
        )+
    };
}

apps_from_instance! {
    En1995Editor(semio_hub_norm_eurocode_materials_en1995_editor::En1995EditorApp): VcsArtifactApp<EditorApp<semio_s_artifact_norm_en1995_editor::En1995PlayApp>>,
    En1995Viewer(semio_hub_norm_eurocode_materials_en1995_viewer::En1995ViewerApp): VcsArtifactApp<ViewerApp<semio_s_artifact_norm_en1995_viewer::En1995Viewer>>,
    En1996Editor(semio_hub_norm_eurocode_materials_en1996_editor::En1996EditorApp): VcsArtifactApp<EditorApp<semio_s_artifact_norm_en1996_editor::En1996PlayApp>>,
    En1996Viewer(semio_hub_norm_eurocode_materials_en1996_viewer::En1996ViewerApp): VcsArtifactApp<ViewerApp<semio_s_artifact_norm_en1996_viewer::En1996Viewer>>,
    En1999Editor(semio_hub_norm_eurocode_materials_en1999_editor::En1999EditorApp): VcsArtifactApp<EditorApp<semio_s_artifact_norm_en1999_editor::En1999PlayApp>>,
    En1999Viewer(semio_hub_norm_eurocode_materials_en1999_viewer::En1999ViewerApp): VcsArtifactApp<ViewerApp<semio_s_artifact_norm_en1999_viewer::En1999Viewer>>,
}
//#endregion 🗃️Apps

/// 🔌️ Builds the Norm Eurocode Materials plugin: one artifact declaration, editor/viewer pair and activation per family.
pub fn plugin() -> Result<Plugin<NormEurocodeMaterialsApps>, PluginAssemblyError> {
    let en1995 = semio_s_artifact_norm_en1995::declaration(semio_s_artifact_norm_en1995::definition().map_err(PluginAssemblyError::definition)?).map_err(PluginAssemblyError::definition)?;
    let en1996 = semio_s_artifact_norm_en1996::declaration(semio_s_artifact_norm_en1996::definition().map_err(PluginAssemblyError::definition)?).map_err(PluginAssemblyError::definition)?;
    let en1999 = semio_s_artifact_norm_en1999::declaration(semio_s_artifact_norm_en1999::definition().map_err(PluginAssemblyError::definition)?).map_err(PluginAssemblyError::definition)?;
    PluginBuilder::<_, NormEurocodeMaterialsApps>::new("norm-eurocode-materials")
        .label(semio_plugin::LocalizedLabel::native("Norm Eurocode Materials", "Norm Eurocode Werkstoffe"))
        .version("0.1.0")
        .tags(["norm", "eurocodes"])
        .package_id("semio:norm-eurocode-materials")
        .shell_hooks(std::sync::Arc::new(semio_s_plugin_norm_app_surface::NormShellHooks))
        .artifact(en1995)
        .artifact(en1996)
        .artifact(en1999)
        .editor::<semio_s_artifact_norm_en1995_editor::En1995PlayApp>(semio_s_artifact_norm_en1995_editor::create_en1995_app())
        .editor_mutation_roster::<semio_s_artifact_norm_en1995_editor::En1995PlayApp>()
        .viewer::<semio_s_artifact_norm_en1995_viewer::En1995Viewer>(semio_s_artifact_norm_en1995_viewer::create_en1995_viewer())
        .viewer_mutation_roster::<semio_s_artifact_norm_en1995_viewer::En1995Viewer>()
        .editor::<semio_s_artifact_norm_en1996_editor::En1996PlayApp>(semio_s_artifact_norm_en1996_editor::create_en1996_app())
        .editor_mutation_roster::<semio_s_artifact_norm_en1996_editor::En1996PlayApp>()
        .viewer::<semio_s_artifact_norm_en1996_viewer::En1996Viewer>(semio_s_artifact_norm_en1996_viewer::create_en1996_viewer())
        .viewer_mutation_roster::<semio_s_artifact_norm_en1996_viewer::En1996Viewer>()
        .editor::<semio_s_artifact_norm_en1999_editor::En1999PlayApp>(semio_s_artifact_norm_en1999_editor::create_en1999_app())
        .editor_mutation_roster::<semio_s_artifact_norm_en1999_editor::En1999PlayApp>()
        .viewer::<semio_s_artifact_norm_en1999_viewer::En1999Viewer>(semio_s_artifact_norm_en1999_viewer::create_en1999_viewer())
        .viewer_mutation_roster::<semio_s_artifact_norm_en1999_viewer::En1999Viewer>()
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_norm_en1995_model::artifact_kind().id })
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_norm_en1996_model::artifact_kind().id })
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_norm_en1999_model::artifact_kind().id })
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
    type Apps = super::NormEurocodeMaterialsApps;
    const ID: &str = "norm-eurocode-materials";
    const POLICY: semio_plugin::MountedOwnerPolicyV1 = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    include!("../../🧪️tests/🛂️descriptor/🦀️.rs");
}
