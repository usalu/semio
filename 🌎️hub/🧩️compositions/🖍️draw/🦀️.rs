//! 🔌️ Plugin root contract — typestate `Plugin::builder` registration for this owner.

use semio_hub_draw_editor_app::{DrawEditorApp, DrawEditorApps};
use semio_hub_draw_viewer_app::{DrawViewerApp, DrawViewerApps};
use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::kernel::{ActivationEvent, CapabilityId, CapabilityRequest};
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::{ExecutionMode, Plugin, PluginApp};
use semio_plugin::PluginBuilder;

/// 🎟️ Draw funds export raster work, encoded capacity and terminal release.
pub const DRAW_MOUNTED_OWNER_POLICY: semio_plugin::MountedOwnerPolicyV1 = {
    let mut policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let export = semio_s_artifact_draw_drawing_editor::export_job::EXECUTION_CONTRACT;
    policy.preparation.maximum_items += export.max_work_units_per_step as usize;
    policy.preparation.maximum_capacity_bytes = semio_s_artifact_draw_drawing::DRAW_EXPORT_MAXIMUM_BYTES;
    policy.close.maximum_release_bytes = policy.preparation.maximum_capacity_bytes;
    policy
};

//#region 🗃️Apps
semio_framework_dispatch_macros::dyn_enum_close! {
    /// 🗃️ Closed runtime app fleet for the draw editor and viewer.
    pub enum DrawApps: PluginApp {
        Editor(DrawEditorApps),
        Viewer(DrawViewerApps),
    }
}

impl From<DrawEditorApp> for DrawApps {
    fn from(app: DrawEditorApp) -> Self {
        Self::Editor(app.into())
    }
}

impl From<DrawViewerApp> for DrawApps {
    fn from(app: DrawViewerApp) -> Self {
        Self::Viewer(app.into())
    }
}
//#endregion 🗃️Apps

/// 🔌️ Builds the plugin surface for host registration. Atomic cutover (ticket
/// 26/08/17/CLEAN-ARTIFACT-STANDARD-SUBSET-MECHANISM): `.declare_artifact(…)` (new declaration
/// tree) replaces `.artifact(declaration())`/`.editor::<>()`/`.viewer::<>()` outright — the old
/// channel is NOT kept alongside it (a second parallel registration channel is the compatibility
/// layer this ticket forbids). `.editor_mutation_roster()`/`.viewer_mutation_roster()` stay: they
/// are an orthogonal, still-supported opt-in (`contributor.list-artifact-mutations`) the new
/// declaration tree's `SurfaceDeclaration.mutation_roster` does not yet wire live (`📓️w1-c-report.md`
/// openQuestion 3) — not a second registration of the artifact/schema/io itself.
/// `.activation(…)`/`.execution(…)`/`.requests(…)` (ticket
/// 26/08/17/MICROKERNEL-POOLED-ACTOR-PLUGIN-RUNTIME M1, `📓️design-abi.md` §3/§6): the host
/// activates one instance whenever a `"2d.drawing"` artifact
/// (`semio_s_artifact_draw_drawing_model::artifact_kind().id`) is opened, this plugin's actor runs `Isolated`
/// (no cross-plugin extension attachment; the canvas gesture FSM's own `loop`s are microstep- and
/// mailbox-bounded within one turn, not a self-tick/`pending_effects` poll — the SDK default
/// holds), and it asks the broker for document write access because `DrawingPlayApp` persists edits
/// back to the open document. No quota declared: draw's ~14 `Effect` call sites
/// (`LoadDocument`/`SetActiveUtility`/`ReplayShellCommand`) are per-turn UI/document effects with
/// no evidence of long-running computation, large held buffers, or high-frequency timers.
pub fn plugin() -> Result<Plugin<DrawApps>, PluginAssemblyError> {
    PluginBuilder::<_, DrawApps>::new("draw")
        .label(semio_plugin::LocalizedLabel::native("Draw", "Zeichnen"))
        .version("0.1.0")
        .package_id("semio:draw")
        .declare_artifact(semio_s_artifact_draw_drawing::artifact())
        .editor_mutation_roster::<semio_s_artifact_draw_drawing_editor::DrawingPlayApp>()
        .viewer_mutation_roster::<semio_s_artifact_draw_drawing_viewer::DrawingViewer>()
        .activation(ActivationEvent::OnArtifactKind { kind: semio_s_artifact_draw_drawing_model::artifact_kind().id })
        .execution(ExecutionMode::Isolated)
        .requests(CapabilityRequest { id: CapabilityId("artifacts.write".into()), scope: "plugin".into(), reason: "persist draw edits to the open document".into(), optional: false })
        .requests(CapabilityRequest { id: CapabilityId("artifact-write".into()), scope: "plugin".into(), reason: "create a new drawing beside the open one".into(), optional: true })
        .try_build()
}

//#region 🧪️SurfaceTests
/// 🧪️ Contract §2.5 surface guarantees: a viewer never mutates the document (type + runtime proof)
/// and both surfaces share one dialect coordinate.
#[cfg(test)]
#[path = "🧪️tests/🔬️surface/🦀️.rs"]
mod surface_tests;
//#endregion 🧪️SurfaceTests
