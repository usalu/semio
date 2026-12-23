//! ↔️ `canvasPointerMove`: the pointer moved over a plan, section or world window. The armed utility's gesture advances (a rubber band follows, a ghost slides, a marquee grows); nothing is written
//! until the gesture commits, and the marks it shows travel in the window transient, never in the document. A batch carries every pointer sample the host coalesced while the previous batch was in flight, oldest
//! first; the tool follows the newest few of them in order and shows its marks once.

use crate::editor::bim::commands::canvas_pointer_down::canvas_pointer;
use semio_s_artifact_bim_model_gestures::editor::bim::gestures::run_trail;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};

canvas_pointer! {
    /// ↔️ The pointer position in canvas pixels with the canvas size, the held modifiers and every coalesced pointer sample of the batch (`[x, y]`, oldest first, the last one being `x`, `y`).
    CanvasPointerMove, "canvas-pointer-move", samples: Vec<[f64; 2]>
}

pub fn handle(payload: &CanvasPointerMove, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    run_trail(ctx, doc, &payload.raw(), &payload.samples)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
