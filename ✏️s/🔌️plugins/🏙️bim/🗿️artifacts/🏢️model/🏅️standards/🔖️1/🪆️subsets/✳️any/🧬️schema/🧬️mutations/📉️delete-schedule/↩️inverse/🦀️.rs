//! ↩️ Inverse of `DeleteSchedule`: one concrete create per removed record (the viewports that placed it, then the schedule) and one setter per removed property or classification, in storage order, so the store, which replays the vector reversed,
//! recreates the schedule before anything that shows it.

use crate::standards::v1::subsets::any::schema::mutations::delete_schedule::DeleteSchedule;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;

pub fn inverse<Op>(payload: &DeleteSchedule, base: &ModelSnapshot) -> Vec<Op>
where
    Op: semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::mutations::cascade::RemovalInverse,
{
    semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::mutations::cascade::inverse(base, std::slice::from_ref(&payload.id))
}
