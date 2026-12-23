//! 🔺️ Diff of `delete-group`: the group goes, its members stay.

use crate::standards::v1::subsets::any::schema::mutations::delete_group::DeleteGroup;
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Entry;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use protocol::{MutationOutcome, OutcomeCode};

pub fn diff(payload: &DeleteGroup, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {
    if !base.groups.contains_key(&payload.id) {
        return MutationOutcome::refuse(OutcomeCode::TargetMissing, format!("Group \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    }
    MutationOutcome::new(ModelDiff::groups(payload.id.clone(), Entry::Deleted))
}
