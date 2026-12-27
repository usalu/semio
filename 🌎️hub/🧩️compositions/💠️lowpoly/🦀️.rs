//! 🔌️ Plugin root contract — typestate `Plugin::builder` registration for this owner.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp};
use semio_plugin::PluginBuilder;

//#region 🗃️Apps
semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app fleet for the lowpoly editor and viewer surfaces.
    pub enum LowpolyApps: PluginApp {
        LowpolyEditor(VcsArtifactApp<EditorApp<crate::editor::lowpoly::LowpolyPlayApp>>),
        LowpolyViewer(VcsArtifactApp<ViewerApp<crate::viewer::lowpoly::LowpolyViewer>>),
    }
}
//#endregion 🗃️Apps

/// 🔌️ Builds the plugin surface for host registration from the artifact's declaration tree (schema, io rows, editor, viewer).
pub fn plugin() -> Result<Plugin<LowpolyApps>, PluginAssemblyError> {
    PluginBuilder::<_, LowpolyApps>::new("lowpoly")
        .label(semio_plugin::LocalizedLabel::native("Lowpoly", "Lowpoly"))
        .version("0.1.0")
        .package_id("semio:lowpoly")
        .tags(["3d-artifacts"])
        .declare_artifact(crate::artifacts::lowpoly::artifact::<LowpolyApps>())
        .editor_mutation_roster::<crate::editor::lowpoly::LowpolyPlayApp>()
        .viewer_mutation_roster::<crate::viewer::lowpoly::LowpolyViewer>()
        .activation(ActivationEvent::OnArtifactKind { kind: crate::artifacts::lowpoly::artifact_kind().id })
        .execution(ExecutionMode::Isolated)
        .requests(CapabilityRequest {
            id: CapabilityId("artifacts.write".into()),
            scope: "plugin".into(),
            reason: "persist lowpoly mesh-edit/paint/UV editor edits to the open document".into(),
            optional: false,
        })
        .try_build()
}

#[cfg(test)]
#[path = "🧪️tests/🔬️surface/🦀️.rs"]
mod surface_tests;
