//! 🔺️ Diff for `change-fire-thermal-inertia`.
use crate::change_fire_thermal_inertia::ChangeFireThermalInertia;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;
pub fn diff(payload: &ChangeFireThermalInertia, base: &En1991Snapshot) -> protocol::MutationOutcome<En1991Diff> {
    if !(payload.new_fire_thermal_inertia.is_finite() && payload.new_fire_thermal_inertia > 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "The value must be greater than 0.", Vec::<String>::new());
    }
    if base.fire_thermal_inertia == payload.new_fire_thermal_inertia {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Value unchanged.");
    }
    protocol::MutationOutcome::new(En1991Diff { fire_thermal_inertia: Some(payload.new_fire_thermal_inertia), ..Default::default() })
}
