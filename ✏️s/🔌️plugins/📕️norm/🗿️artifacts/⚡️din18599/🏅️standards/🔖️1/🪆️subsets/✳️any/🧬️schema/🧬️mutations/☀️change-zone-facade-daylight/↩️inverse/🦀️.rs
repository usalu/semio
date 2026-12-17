//! ↩️ Inverse facade daylight evidence change.

use crate::change_zone_facade_daylight::ChangeZoneFacadeDaylight;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;

pub fn inverse<Op>(payload: &ChangeZoneFacadeDaylight, base: &Din18599Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<ChangeZoneFacadeDaylight> {
    Ok(base.zones.iter().find(|row| row.id == payload.zone_id).map(|row| vec![Op::from(ChangeZoneFacadeDaylight { zone_id: payload.zone_id.clone(), new_facade_daylight: row.facade_daylight.clone() })]).unwrap_or_default())
}
