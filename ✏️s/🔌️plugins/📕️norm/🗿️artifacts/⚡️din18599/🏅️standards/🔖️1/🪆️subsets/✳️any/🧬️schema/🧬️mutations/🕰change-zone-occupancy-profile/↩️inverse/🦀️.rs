//! ↩️ Inverse occupancy profile change.

use crate::change_zone_occupancy_profile::ChangeZoneOccupancyProfile;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

pub fn inverse<Op>(payload: &ChangeZoneOccupancyProfile, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<ChangeZoneOccupancyProfile> {
    Ok(base.zones.iter().find(|row| row.id == payload.zone_id).map(|row| vec![Op::from(ChangeZoneOccupancyProfile { zone_id: payload.zone_id.clone(), new_occupancy_profile: row.occupancy_profile })]).unwrap_or_default())
}
