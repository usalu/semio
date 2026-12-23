//! 🔺️ Diff constructor for `SetRoofTypeOf`: a one-field roof patch. The roof type must exist; the layers and volumes are inferred from it.

use crate::standards::v1::subsets::any::schema::mutations::set_roof_type_of::SetRoofTypeOf;
use semio_s_artifact_bim_model_tests_2::standards::v1::subsets::any::schema::diff::patches::building_elements::ceilings_roofs_openings::RoofPatch;
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Entry;
use semio_s_artifact_bim_model_diff::standards::v1::subsets::any::schema::diff::ModelDiff;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use protocol::{MutationOutcome, OutcomeCode};

pub fn diff(payload: &SetRoofTypeOf, base: &ModelSnapshot) -> MutationOutcome<ModelDiff> {
    let Some(roof) = base.roofs.get(&payload.id) else {
        return MutationOutcome::refuse(OutcomeCode::TargetMissing, format!("Roof \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    if !base.roof_types.contains_key(&payload.roof_type) {
        return MutationOutcome::refuse(OutcomeCode::TargetMissing, format!("Roof type \"{}\" does not exist.", payload.roof_type), ["roof_type"]);
    }
    if roof.roof_type == payload.roof_type {
        return MutationOutcome::refuse(OutcomeCode::NoOp, format!("Roof \"{}\" already is of type \"{}\".", payload.id, payload.roof_type), [payload.id.clone()]);
    }
    MutationOutcome::new(ModelDiff::roofs(payload.id.clone(), Entry::Patched(RoofPatch { roof_type: Some(payload.roof_type.clone()), ..Default::default() })))
}
