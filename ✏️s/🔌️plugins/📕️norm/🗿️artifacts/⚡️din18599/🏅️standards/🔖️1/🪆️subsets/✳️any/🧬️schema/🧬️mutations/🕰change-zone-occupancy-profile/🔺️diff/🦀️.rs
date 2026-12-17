//! 🔺️ Sparse occupancy profile change.

use crate::change_zone_occupancy_profile::ChangeZoneOccupancyProfile;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;
use semio_s_artifact_norm_din18599_diff::{Din18599Diff, Din18599ZonesRows, Din18599ZonesPatch, Din18599ZonesPatchOccupancyProfileValue};

pub fn diff(payload: &ChangeZoneOccupancyProfile, base: &Din18599Snapshot) -> protocol::MutationOutcome<Din18599Diff> {
    let Some(row) = base.zones.iter().find(|row| row.id == payload.zone_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Zone \"{}\" does not exist.", payload.zone_id), [payload.zone_id.clone()]);
    };
    if row.occupancy_profile == payload.new_occupancy_profile {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Zone occupancy profile already has this value.");
    }
    protocol::MutationOutcome::new(Din18599Diff { zones: Some(Din18599ZonesRows::modification(&payload.zone_id, Din18599ZonesPatch { occupancy_profile: Some(Din18599ZonesPatchOccupancyProfileValue { value: payload.new_occupancy_profile }), ..Default::default() })), ..Default::default() })
}
