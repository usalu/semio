//! ✂️ `splitWall`: splits the given walls, or the selected walls, at one fraction of their axis through one `split-wall` mutation each, in one gesture and so one history row. The
//! fraction is typed as `0.25`, `0,25` or `25%` and is empty for the middle; the new halves get ids minted from the authoring seed and the result selects both parts.

use semio_s_artifact_bim_model_entities::editor::bim::entities::id_taken;
use semio_s_artifact_bim_model_interaction::editor::bim::interaction::BIM_ELEMENT_DOMAIN;
use semio_s_artifact_bim_model_kit::editor::bim::kit::{fault, select_effect, IdMint};
use semio_s_artifact_bim_model_dispatch_context::editor::bim::dispatch_context::BimDispatchCtx;
use semio_s_artifact_bim_model_mut_any_190::standards::v1::subsets::any::schema::mutations::ModelMutation;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_bim_model_tests::editor::bim::config::{BimConfig, BimConfigMutation};
use value_derive::{FromValue, ToValue};

/// 🔢️ The fraction a wall splits at when none is typed.
pub const MIDDLE: f64 = 0.5;

#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[dsl(keyword = "split-wall-at")]
pub struct SplitWallAt {
    pub ids: Vec<String>,
    pub at: String,
}

/// 🔢️ The fraction a typed text means: empty is the middle, `25%` is a quarter, a decimal comma is accepted; only a value strictly between 0 and 1 counts.
pub fn fraction(text: &str) -> Option<f64> {
    let text = text.trim();
    if text.is_empty() {
        return Some(MIDDLE);
    }
    let (number, scale) = text.strip_suffix('%').map_or((text, 1.0), |rest| (rest, 0.01));
    let value = number.trim().replace(',', ".").parse::<f64>().ok()? * scale;
    (value.is_finite() && value > 0.0 && value < 1.0).then_some(value)
}

pub fn handle(payload: &SplitWallAt, doc: &ArtifactView<'_, ModelSnapshot>, _cfg: &ConfigView<'_, BimConfig>, ctx: &mut BimDispatchCtx) -> Result<Emit<ModelMutation, BimConfigMutation>, Fault> {
    let snapshot = doc.snapshot;
    let t = fraction(&payload.at).ok_or_else(|| fault("bim.split.fraction-invalid", format!("'{}' is not a fraction strictly between 0 and 1", payload.at)))?;
    let listed = ctx.named(&payload.ids)?;
    let walls = semio_s_artifact_bim_model_coordination::editor::bim::commands::flip_walls::walls_of(snapshot, &listed, &ctx.selected);
    if walls.is_empty() {
        return Err(fault("bim.split.target-missing", "no wall to split among the targets"));
    }
    let mut mint = IdMint::new(doc.operation_optional());
    let mut mutations = Vec::new();
    let mut parts = Vec::new();
    for wall in walls {
        let new_id = mint.mint("wall", |id| id_taken(snapshot, id));
        parts.push(("wall".to_string(), wall.clone()));
        parts.push(("wall".to_string(), new_id.clone()));
        mutations.push(ModelMutation::SplitWall(semio_s_artifact_bim_model_mut_any_177::standards::v1::subsets::any::schema::mutations::split_wall::SplitWall { id: wall.clone(), t, new_id }));
    }
    let mut emit = Emit::mutations(mutations);
    emit.effects.push(select_effect(BIM_ELEMENT_DOMAIN, &parts, "replace"));
    Ok(emit)
}


