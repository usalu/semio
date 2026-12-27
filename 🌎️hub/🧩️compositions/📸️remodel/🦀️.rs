//! 🔌️ Plugin root contract — typestate `Plugin::builder` registration for this owner.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest, QuotaSchema};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp};
use semio_plugin::PluginBuilder;

//#region 🗃️Apps
semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app fleet for the remodel editor and viewer surfaces.
    pub enum RemodelApps: PluginApp {
        Editor(VcsArtifactApp<EditorApp<crate::editor::remodeling::RemodelingPlayApp>>),
        Viewer(VcsArtifactApp<ViewerApp<crate::viewer::remodeling::RemodelingViewer>>),
    }
}
//#endregion 🗃️Apps

/// 🔌️ Builds the plugin surface for host registration. `.declare_artifact(…)` (ticket
/// 26/08/17/CLEAN-ARTIFACT-STANDARD-SUBSET-MECHANISM design.md §2) replaces `.artifact(declaration())`
/// together with `.editor::<>()` + `.viewer::<>()` outright — a second parallel registration channel is the
/// compatibility layer this ticket forbids, so the old calls are gone rather than kept alongside.
/// That cutover is also what finally reaches ShellHost's example picker: `manifest.apps[].examples`
/// is fed from `SubsetDeclaration.examples`, a field the bare `AppDefinition` the old `.editor::<>()`
/// took never had. `.editor_mutation_roster()`/`.viewer_mutation_roster()` stay — an orthogonal
/// `contributor.list-artifact-mutations` opt-in the declaration tree's `SurfaceDeclaration.mutation_roster`
/// does not yet wire live, not a second registration of the artifact/schema/io itself.
pub fn plugin() -> Result<Plugin<RemodelApps>, PluginAssemblyError> {
    PluginBuilder::<_, RemodelApps>::new("remodel")
        .label(semio_plugin::LocalizedLabel::native("Remodel", "Umbau"))
        .version("0.1.0")
        .package_id("semio:remodel")
        .tags(["3d-artifacts"])
        .declare_artifact(crate::artifacts::remodeling::artifact())
        .editor_mutation_roster::<crate::editor::remodeling::RemodelingPlayApp>()
        .viewer_mutation_roster::<crate::viewer::remodeling::RemodelingViewer>()
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_remodel_remodeling_schema::standards::v1::subsets::any::schema::artifact_kind().id })
        .execution(ExecutionMode::Isolated)
        .quota(QuotaSchema { memory_bytes: Some(2 * 1024 * 1024 * 1024), minimum_memory_bytes: Some(512 * 1024 * 1024), ..QuotaSchema::default() })
        .requests(CapabilityRequest {
            id: CapabilityId("artifacts.write".into()),
            scope: "plugin".into(),
            reason: "persist reconstruction results (job status, sparse cloud, camera trajectory, mesh, qc, geo products) to the open document".into(),
            optional: false,
        })
        .requests(CapabilityRequest {
            id: CapabilityId("ui.dialog".into()),
            scope: "plugin".into(),
            reason: "the import-frames command opens a file-open dialog (Effect::RequestFileOpen) and import-video opens a media-frame-picker dialog (Effect::RequestMediaFrames)".into(),
            optional: false,
        })
        .try_build()
}

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️surface/🦀️.rs"]
mod surface_tests;
//#endregion 🧪️Tests
