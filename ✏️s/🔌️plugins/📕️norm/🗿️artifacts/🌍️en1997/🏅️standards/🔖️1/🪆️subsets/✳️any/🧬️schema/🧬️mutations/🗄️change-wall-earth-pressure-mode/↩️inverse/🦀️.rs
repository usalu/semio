//! ↩️ `change-wall-earth-pressure-mode` inverse: restores the previous `earth_pressure_mode`.

use crate::change_wall_earth_pressure_mode::ChangeWallEarthPressureMode;
use semio_s_artifact_norm_en1997_model::En1997Snapshot;

pub fn inverse(payload: &ChangeWallEarthPressureMode, base: &En1997Snapshot) -> Option<crate::change_wall_earth_pressure_mode::ChangeWallEarthPressureMode> {
    match base.retaining_walls.iter().find(|row| row.id == payload.id) {
        Some(row) => Some(ChangeWallEarthPressureMode { id: payload.id.clone(), new_earth_pressure_mode: row.earth_pressure_mode }),
        None => None,
    }
}
