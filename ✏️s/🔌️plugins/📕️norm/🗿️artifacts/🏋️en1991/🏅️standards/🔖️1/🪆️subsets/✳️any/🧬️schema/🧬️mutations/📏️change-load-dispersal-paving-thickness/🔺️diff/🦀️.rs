//! 📏 `change-load-dispersal-paving-thickness` diff: patches `pavement_thickness` of the addressed load dispersal row.

use crate::change_load_dispersal_paving_thickness::ChangeLoadDispersalPavingThickness;
use semio_s_artifact_norm_en1991_diff::{En1991Diff, En1991LoadDispersalDelta, En1991LoadDispersalPatch};
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

pub fn diff(payload: &ChangeLoadDispersalPavingThickness, base: &En1991Snapshot) -> protocol::MutationOutcome<En1991Diff> {
    if !(payload.new_pavement_thickness.is_finite() && payload.new_pavement_thickness >= 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be at least 0.", Vec::<String>::new());
    }
    let Some(r0) = base.load_dispersals.iter().find(|row| row.id == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Load dispersal {} does not exist.", payload.id), [payload.id.clone()]);
    };
    if r0.pavement_thickness == payload.new_pavement_thickness {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "The load dispersal already has this value.");
    }
    protocol::MutationOutcome::new(En1991Diff { load_dispersals: En1991LoadDispersalDelta::modification(&payload.id, En1991LoadDispersalPatch { pavement_thickness: Some(payload.new_pavement_thickness), ..Default::default() }), ..Default::default() })
}
