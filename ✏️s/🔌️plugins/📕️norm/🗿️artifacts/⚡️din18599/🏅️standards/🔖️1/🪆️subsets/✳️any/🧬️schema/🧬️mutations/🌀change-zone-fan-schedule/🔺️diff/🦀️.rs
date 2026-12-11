//! 🔺️ `change-zone-fan-schedule` sparse diff.

use crate::change_zone_fan_schedule::ChangeZoneFanSchedule;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;
use semio_s_artifact_norm_din18599_diff::{Din18599Diff, Din18599ZonesRows, Din18599ZonesPatch, Din18599ZonesPatchFanScheduleValue};

pub fn diff(payload: &ChangeZoneFanSchedule, base: &Din18599Snapshot) -> protocol::MutationOutcome<Din18599Diff> {
    let Some(row) = base.zones.iter().find(|row| row.id == payload.zone_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Zone \"{}\" does not exist.", payload.zone_id), [payload.zone_id.clone()]);
    };
    if row.fan_schedule == payload.new_fan_schedule {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Zone fan schedule already has this value.");
    }
    protocol::MutationOutcome::new(Din18599Diff {
        zones: Some(Din18599ZonesRows::modification(&payload.zone_id, Din18599ZonesPatch { fan_schedule: Some(Din18599ZonesPatchFanScheduleValue { value: payload.new_fan_schedule.clone() }), ..Default::default() })),
        ..Default::default()
    })
}
