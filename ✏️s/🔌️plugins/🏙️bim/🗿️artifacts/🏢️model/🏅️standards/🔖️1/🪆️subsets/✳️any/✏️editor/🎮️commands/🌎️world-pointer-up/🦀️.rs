//! 🌎️ `worldPointerUp`: the press in the 3D window ended on the working plane. A press-drag commits (a moved selection, a dragged handle).

use semio_s_artifact_bim_model_dispatch_context::editor::bim::gestures::session::ToolEvent;
use crate::editor::bim::commands::world_pointer_down::world_pointer;
use crate::editor::bim::gestures::run;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};

world_pointer! {
    /// 🌎️ The release on the working plane.
    WorldPointerUp, "world-pointer-up"
}

pub fn handle(payload: &WorldPointerUp, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let raw = payload.raw();
    if raw.ground.is_none() {
        return Ok(Emit::default());
    }
    run(ctx, doc, |pointer| ToolEvent::Up(*pointer), &raw)
}
