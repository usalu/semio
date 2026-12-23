//! 🔄️ `flipOpenings`: turns the given or selected doors and windows, one `set-opening` each in one history row. Without an axis each press steps through the four orientations; `hand`
//! or `facing` toggles just that one. Voids have no orientation and are skipped.

use semio_s_artifact_bim_model_move_storey::editor::bim::clipboard::visible;
use semio_s_artifact_bim_model_authored::editor::bim::entities::field_codecs::partial;
use semio_s_artifact_bim_model_kit::editor::bim::kit::fault;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::leaves::set_opening::SetOpening;
use semio_s_artifact_bim_model_schema::standards::v1::subsets::any::schema::snapshot::values::OpeningKind;
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use value_derive::{FromValue, ToValue};

#[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "flip-openings")]
pub struct FlipOpenings {
    pub ids: Vec<String>,
    pub axis: String,
}

/// 🔄️ The mutation that turns one door or window; none for anything without an orientation.
pub fn flipped(snapshot: &ModelSnapshot, id: &str, axis: &str) -> Option<ModelMutation> {
    let opening = snapshot.openings.get(id).filter(|opening| !matches!(opening.kind, OpeningKind::Void { .. }))?;
    let (hand, facing) = (!opening.flip_hand, !opening.flip_facing);
    let mut payload = match axis {
        "facing" => partial::<SetOpening, _>(id, "flip_facing", &facing)?,
        _ => partial::<SetOpening, _>(id, "flip_hand", &hand)?,
    };
    if axis.is_empty() && !hand {
        payload.flip_facing = Some(facing);
    }
    Some(ModelMutation::SetOpening(payload))
}

pub fn handle(payload: &FlipOpenings, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let listed = ctx.named(&payload.ids)?;
    let wanted = if listed.is_empty() { visible(doc.snapshot, ctx, &ctx.selected) } else { listed };
    let mutations: Vec<ModelMutation> = wanted.iter().filter_map(|id| flipped(doc.snapshot, id, &payload.axis)).collect();
    if mutations.is_empty() {
        return Err(fault("bim.flip.opening-missing", "no door or window to flip among the targets"));
    }
    Ok(Emit::mutations(mutations))
}
