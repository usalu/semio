//! 🌡️ `change-zone-local-thermal-comfort` diff - patches the one optional record of the row with that id; an id the document does not hold is a `mutation.invariant`.

use crate::change_zone_local_thermal_comfort::ChangeZoneLocalThermalComfort;
use semio_s_artifact_norm_din16798_diff::{Din16798Diff, Din16798ZoneDelta, Din16798ZonePatch};
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

pub fn diff(payload: &ChangeZoneLocalThermalComfort, base: &Din16798Snapshot) -> protocol::MutationOutcome<Din16798Diff> {
    let Some(row) = base.zones.iter().find(|row| row.id == payload.zone_id) else {
        return protocol::MutationOutcome::fatal("mutation.invariant", "zone not found", Vec::<String>::new());
    };
    let e = &payload.new_local_thermal_comfort;
    if [e.head_air_temperature_c, e.ankle_air_temperature_c, e.floor_surface_temperature_c, e.warm_ceiling_asymmetry_k, e.cool_wall_asymmetry_k, e.cool_ceiling_asymmetry_k, e.warm_wall_asymmetry_k].into_iter().flatten().any(|value| !value.is_finite()) || [e.warm_ceiling_asymmetry_k, e.cool_wall_asymmetry_k, e.cool_ceiling_asymmetry_k, e.warm_wall_asymmetry_k].into_iter().flatten().any(|value| value < 0.0) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "local comfort requires finite measurements and nonnegative asymmetries", Vec::<String>::new());
    }
    if row.local_thermal_comfort.as_ref() == Some(&payload.new_local_thermal_comfort) {
        return protocol::MutationOutcome::new(Din16798Diff::default());
    }
    let patch = Din16798ZonePatch { local_thermal_comfort: Some(payload.new_local_thermal_comfort.clone()), ..Default::default() };
    protocol::MutationOutcome::new(Din16798Diff { zones: Din16798ZoneDelta::modification(&row.id, patch), ..Default::default() })
}
