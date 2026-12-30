//! 🔺️ Diff for `change-fire-compartment-height`.
use crate::change_fire_compartment_height::ChangeFireCompartmentHeight;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;
pub fn diff(payload: &ChangeFireCompartmentHeight, base: &En1991Snapshot) -> protocol::MutationOutcome<En1991Diff> {
    if !(payload.new_fire_compartment_height.is_finite() && payload.new_fire_compartment_height > 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be greater than 0.", Vec::<String>::new());
    }
    if base.fire_compartment_height == payload.new_fire_compartment_height {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Value unchanged.");
    }
    protocol::MutationOutcome::new(En1991Diff { fire_compartment_height: Some(payload.new_fire_compartment_height), ..Default::default() })
}
