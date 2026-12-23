//! 🔺️ Diff constructor for `DeleteView`: the view leaves in one sparse diff together with its annotations, viewports, properties and classifications; a view with detail views is refused (see the shared cascade).
//! The outcome carries a cascade note when more than the view leaves.

use crate::standards::v1::subsets::any::schema::mutations::delete_view::DeleteView;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use protocol::{MutationOutcome, OutcomeCode};

pub fn diff(payload: &DeleteView, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {
    if !base.views.contains_key(&payload.id) {
        return MutationOutcome::refuse(OutcomeCode::TargetMissing, format!("View \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    }
    if base.views.values().any(|view| view.detail_of.as_ref() == Some(&payload.id)) {
        return MutationOutcome::refuse(OutcomeCode::TargetReferenced, format!("View \"{}\" has detail views; delete them first.", payload.id), [payload.id.clone()]);
    }
    semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::mutations::cascade::outcome(base, std::slice::from_ref(&payload.id), "View", Some(&payload.id))
}
