//! 🚪️ `canvasEscape` (Escape): cancels the gesture in progress with zero trace: the chain, polygon, drag or marquee is dropped and the line typed into the window's entry field is emptied;
//! what was already written stays written.

use crate::editor::bim::gestures::{keep_entry, run_keyed};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::ToolEvent;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use value_derive::{FromValue, ToValue};

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "canvas-escape")]
pub struct CanvasEscape {}

pub fn handle(_payload: &CanvasEscape, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let emit = run_keyed(ctx, doc, ToolEvent::Escape)?;
    keep_entry(ctx, "");
    ctx.end_entry();
    if let Some(transient) = ctx.transient_out.as_mut().filter(|transient| transient.gesture.stage == 0) {
        transient.preview = Default::default();
        ctx.stepped = true;
    }
    Ok(emit)
}


