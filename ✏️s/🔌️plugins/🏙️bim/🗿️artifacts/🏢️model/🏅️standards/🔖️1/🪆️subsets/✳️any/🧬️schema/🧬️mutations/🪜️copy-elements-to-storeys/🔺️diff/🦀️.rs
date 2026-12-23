//! 🔺️ Diff constructor for `CopyElementsToStoreys`: the created records of one copy per target storey. Refused: what a copy refuses, an unknown storey, a storey the levels
//! of the elements do not reach, a hosted railing that would leave its host, a blank prefix and a vector that is not finite.

use semio_s_artifact_bim_model_modify::standards::v1::subsets::any::schema::mutations::modify::copies::{rebased, Rebase, Rebased};
use crate::standards::v1::subsets::any::schema::mutations::copy_elements_to_storeys::CopyElementsToStoreys;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use protocol::{ColdMutationDiff as _, MutationOutcome, OutcomeCode};

/// 🏘️ The parts the payload adds to `base`, or its refusal.
pub fn parts(payload: &CopyElementsToStoreys, base: &ModelSnapshot) -> Result<Rebased, MutationOutcome<ModelDiff>> {
    if !(payload.vector.x.is_finite() && payload.vector.y.is_finite()) {
        return Err(MutationOutcome::refuse(OutcomeCode::Invariant, "A translation must be a finite vector.", ["vector"]));
    }
    if payload.prefix.trim().is_empty() {
        return Err(MutationOutcome::refuse(OutcomeCode::Invariant, "A copy needs a non-blank id prefix.", ["prefix"]));
    }
    if let Some(missing) = payload.storeys.iter().find(|storey| !base.storeys.contains_key(*storey)) {
        return Err(MutationOutcome::refuse(OutcomeCode::TargetMissing, format!("Storey \"{missing}\" does not exist."), [missing.clone()]));
    }
    let targets: Vec<Option<String>> = if payload.storeys.is_empty() { vec![None] } else { payload.storeys.iter().cloned().map(Some).collect() };
    rebased(base, base, &payload.ids, payload.vector, &targets, &payload.prefix).map_err(|refused| match refused {
        Rebase::Selection(refusal) => refusal.outcome(),
        Rebase::StoreyMissing(storey) => MutationOutcome::refuse(OutcomeCode::TargetMissing, format!("The elements find no storey at their height from \"{storey}\"."), [storey]),
        Rebase::HostLeft(railing) => MutationOutcome::refuse(OutcomeCode::Invariant, format!("Railing \"{railing}\" only follows its host, which stays behind."), [railing]),
    })
}

pub fn diff(payload: &CopyElementsToStoreys, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {
    match parts(payload, base) {
        Err(refused) => refused,
        Ok(built) => {
            let mut diff = ModelDiff::default();
            for part in built.parts {
                diff.absorb(part.diff);
            }
            let outcome = MutationOutcome::new(diff);
            if built.carried == 0 {
                outcome
            } else {
                outcome.info(OutcomeCode::Cascade, format!("{} opening(s) were copied with their hosts.", built.carried))
            }
        }
    }
}
