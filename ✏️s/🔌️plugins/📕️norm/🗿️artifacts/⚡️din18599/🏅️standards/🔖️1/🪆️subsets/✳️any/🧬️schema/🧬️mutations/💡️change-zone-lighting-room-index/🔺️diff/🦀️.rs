//! 🔺️ Sparse lighting room index evidence change.

use crate::change_zone_lighting_room_index::ChangeZoneLightingRoomIndex;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;
use semio_s_artifact_norm_din18599_diff::{Din18599Diff, Din18599ZonesRows, Din18599ZonesPatch, Din18599ZonesPatchLightingRoomIndexValue};

pub fn diff(payload: &ChangeZoneLightingRoomIndex, base: &Din18599Snapshot) -> protocol::MutationOutcome<Din18599Diff> {
    let Some(row) = base.zones.iter().find(|row| row.id == payload.zone_id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Zone \"{}\" does not exist.", payload.zone_id), [payload.zone_id.clone()]);
    };
    if row.lighting_room_index == payload.new_lighting_room_index {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "Zone lighting room index evidence already has this value.");
    }
    protocol::MutationOutcome::new(Din18599Diff { zones: Some(Din18599ZonesRows::modification(&payload.zone_id, Din18599ZonesPatch { lighting_room_index: Some(Din18599ZonesPatchLightingRoomIndexValue { value: payload.new_lighting_room_index.clone() }), ..Default::default() })), ..Default::default() })
}
