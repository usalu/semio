//! ↩️ Inverse lighting room index evidence change.

use crate::change_zone_lighting_room_index::ChangeZoneLightingRoomIndex;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

pub fn inverse<Op>(payload: &ChangeZoneLightingRoomIndex, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<ChangeZoneLightingRoomIndex> {
    Ok(base.zones.iter().find(|row| row.id == payload.zone_id).map(|row| vec![Op::from(ChangeZoneLightingRoomIndex { zone_id: payload.zone_id.clone(), new_lighting_room_index: row.lighting_room_index.clone() })]).unwrap_or_default())
}
