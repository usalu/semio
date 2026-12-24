//! 🔺️ Diff constructor for `DeleteSchedule`: the schedule leaves in one sparse diff together with the viewports that place it on sheets, its properties and classifications (see the shared cascade). Its rows and totals are inferred. The outcome
//! carries a cascade note when more than the schedule leaves.

use crate::standards::v1::subsets::any::schema::mutations::delete_schedule::DeleteSchedule;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::mutations::cascade;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use protocol::{MutationOutcome, OutcomeCode};

pub fn diff(payload: &DeleteSchedule, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {
    if !base.schedules.contains_key(&payload.id) {
        return MutationOutcome::refuse(OutcomeCode::TargetMissing, format!("Schedule \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    }
    cascade::outcome(base, std::slice::from_ref(&payload.id), "Schedule", Some(&payload.id))
}
