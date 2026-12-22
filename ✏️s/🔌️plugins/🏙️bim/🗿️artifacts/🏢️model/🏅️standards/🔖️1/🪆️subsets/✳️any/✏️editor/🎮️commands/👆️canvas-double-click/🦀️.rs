//! 👆️ `canvasDoubleClick`: with the select utility a double click on a section or elevation marker of the plan opens its view; else a double click finishes the gesture in progress where it has an end of its own (a railing, a slab or roof polygon, a wall chain).

use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::ToolEvent;
use crate::editor::bim::commands::canvas_pointer_down::canvas_pointer;
use semio_s_artifact_bim_model_gestures::editor::bim::gestures::run;
use semio_s_artifact_bim_model_kit::editor::bim::modes::edit::windows::plan;
use semio_s_artifact_bim_model_kit::editor::bim::utilities::DEFAULT_UTILITY;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};

canvas_pointer! {
    /// 👆️ The double click position in canvas pixels with the canvas size.
    CanvasDoubleClick, "canvas-double-click"
}

pub fn handle(payload: &CanvasDoubleClick, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    if ctx.window_kind == plan::WINDOW_KIND_ID && ctx.utility == DEFAULT_UTILITY {
        let marker = [payload.x, payload.y, payload.width, payload.height];
        if let Some(effect) = ctx.view.and_then(|view| plan::markers::opened_at(view, doc.snapshot, &ctx.plan, marker)) {
            return Ok(Emit { effects: vec![effect], ..Emit::default() });
        }
    }
    run(ctx, doc, |pointer| ToolEvent::Double(*pointer), &payload.raw())
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
