//! 🔺️ Diff for `change-beam-steel-designation`: the name and every dimension of the section, so a merged earlier change of one dimension never outlives the new profile.
use crate::change_beam_steel_designation::ChangeBeamSteelDesignation;
use semio_s_artifact_norm_en1994_model::En1994Snapshot;
use semio_s_artifact_norm_en1994_diff::{En1994Diff, En1994BeamsRows, En1994BeamsPatch};

pub fn diff(payload: &ChangeBeamSteelDesignation, base: &En1994Snapshot) -> protocol::MutationOutcome<En1994Diff> {
    let Some(index) = base.beams.iter().position(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("beam {} does not exist.", payload.id), [payload.id.clone()]);
    };
    let Some(beam) = base.beams.get(index) else {
        return protocol::MutationOutcome::error("mutation.target-missing", "beam missing", [index.to_string()]);
    };
    let next = beam.steel.renamed(&payload.new_designation);
    if beam.steel == next {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "unchanged");
    }
    protocol::MutationOutcome::new(En1994Diff {
        beams: Some(En1994BeamsRows::modification(&payload.id, En1994BeamsPatch {
            steel_designation: Some(next.designation),
            steel_height_m: Some(next.height_m),
            steel_width_m: Some(next.width_m),
            steel_tw_m: Some(next.tw_m),
            steel_tf_m: Some(next.tf_m),
            steel_a_m2: Some(next.a_m2),
            steel_w_pl_y_m3: Some(next.w_pl_y_m3),
            steel_i_y_m4: Some(next.i_y_m4),
            steel_a_v_m2: Some(next.a_v_m2),
            steel_r_m: Some(next.r_m),
            ..Default::default()
        })),
        ..Default::default()
    })
}
