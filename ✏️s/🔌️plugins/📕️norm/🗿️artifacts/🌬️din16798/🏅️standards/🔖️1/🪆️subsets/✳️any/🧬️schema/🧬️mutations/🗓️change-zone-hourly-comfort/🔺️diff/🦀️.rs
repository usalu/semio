//! 🗓️ `change-zone-hourly-comfort` diff - patches the one optional record of the row with that id; an id the document does not hold is a `mutation.invariant`.

use crate::change_zone_hourly_comfort::ChangeZoneHourlyComfort;
use semio_s_artifact_norm_din16798_diff::{Din16798Diff, Din16798ZoneDelta, Din16798ZonePatch};
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

pub fn diff(payload: &ChangeZoneHourlyComfort, base: &Din16798Snapshot) -> protocol::MutationOutcome<Din16798Diff> {
    let Some(row) = base.zones.iter().find(|row| row.id == payload.zone_id) else {
        return protocol::MutationOutcome::fatal("mutation.invariant", "zone not found", Vec::<String>::new());
    };
    if payload.new_hourly_comfort.samples.len() != 8760 || !payload.new_hourly_comfort.reference_height_m.is_finite() || payload.new_hourly_comfort.reference_height_m <= 0.0 || payload.new_hourly_comfort.samples.iter().any(|sample| !sample.outdoor_mean_c.is_finite() || !sample.operative_c.is_finite() || !sample.occupied_fraction.is_finite() || !(0.0..=1.0).contains(&sample.occupied_fraction)) {
        return protocol::MutationOutcome::fatal("mutation.invariant", "hourly comfort requires a positive reference height and exactly 8760 valid samples", Vec::<String>::new());
    }
    if row.hourly_comfort.as_ref() == Some(&payload.new_hourly_comfort) {
        return protocol::MutationOutcome::new(Din16798Diff::default());
    }
    let patch = Din16798ZonePatch { hourly_comfort: Some(payload.new_hourly_comfort.clone()), ..Default::default() };
    protocol::MutationOutcome::new(Din16798Diff { zones: Din16798ZoneDelta::modification(&row.id, patch), ..Default::default() })
}
