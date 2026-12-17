//! 🔺️ Sparse facade daylight evidence change.

use crate::change_zone_facade_daylight::ChangeZoneFacadeDaylight;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;
use semio_s_artifact_norm_din18599_diff::{Din18599Diff, Din18599ZonesRows, Din18599ZonesPatch, Din18599ZonesPatchFacadeDaylightValue};

pub fn diff(payload: &ChangeZoneFacadeDaylight, base: &Din18599Snapshot) -> protocol::MutationOutcome<Din18599Diff> {
    let Some(row) = base.zones.iter().find(|row| row.id == payload.zone_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Zone \"{}\" does not exist.", payload.zone_id), [payload.zone_id.clone()]);
    };
    if row.facade_daylight == payload.new_facade_daylight {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Zone facade daylight evidence already has this value.");
    }
    protocol::MutationOutcome::new(Din18599Diff { zones: Some(Din18599ZonesRows::modification(&payload.zone_id, Din18599ZonesPatch { facade_daylight: Some(Din18599ZonesPatchFacadeDaylightValue { value: payload.new_facade_daylight.clone() }), ..Default::default() })), ..Default::default() })
}
