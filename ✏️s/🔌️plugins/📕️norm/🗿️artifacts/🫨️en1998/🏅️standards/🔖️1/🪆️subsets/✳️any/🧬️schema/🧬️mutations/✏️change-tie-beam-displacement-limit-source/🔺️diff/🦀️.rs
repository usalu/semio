//! ✏️ `change-tie-beam-displacement-limit-source` diff: patches `displacement_limit_source` of the addressed tie_beam row.

use crate::change_tie_beam_displacement_limit_source::ChangeTieBeamDisplacementLimitSource;
use semio_s_artifact_norm_en1998_diff::{En1998Diff, En1998TieBeamDelta, En1998TieBeamPatch};
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

pub fn diff(payload: &ChangeTieBeamDisplacementLimitSource, base: &En1998Snapshot) -> protocol::MutationOutcome<En1998Diff> {
    let Some(r0) = base.tie_beams.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("tie_beam {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r0.displacement_limit_source == payload.new_displacement_limit_source {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The tie_beam already has this value.");
    }
    protocol::MutationOutcome::new(En1998Diff { tie_beams: En1998TieBeamDelta::modification(&payload.id, En1998TieBeamPatch { displacement_limit_source: Some(payload.new_displacement_limit_source.clone()), ..Default::default() }), ..Default::default() })
}
