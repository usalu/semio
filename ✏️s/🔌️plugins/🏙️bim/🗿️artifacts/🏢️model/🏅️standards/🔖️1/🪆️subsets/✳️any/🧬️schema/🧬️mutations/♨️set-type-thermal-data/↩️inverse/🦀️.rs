//! ↩️ Inverse of `SetTypeThermalData`: an absolute `SetTypeThermalData` restoring the base value of exactly the fields the forward really changes, none when the type is absent or nothing changes.

use crate::standards::v1::subsets::any::schema::mutations::set_type_thermal_data::SetTypeThermalData;
use semio_s_artifact_bim_model_snapshot::standards::v1::subsets::any::schema::snapshot::ModelSnapshot;
use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::schema::diff::algebra::Patch;

pub fn inverse<Op>(payload: &SetTypeThermalData, base: &ModelSnapshot) -> Vec<Op>
where
    Op: From<crate::standards::v1::subsets::any::schema::mutations::set_type_thermal_data::SetTypeThermalData>,
{
    let restore = if let Some(record) = base.window_types.get(&payload.id) {
        let patch = payload.window_patch().minimal(record).restoring(record);
        SetTypeThermalData { id: payload.id.clone(), u_value: patch.u_value, g_value: patch.g_value, visible_transmittance: patch.visible_transmittance, frame_fraction: patch.frame_fraction }
    } else if let Some(record) = base.curtain_wall_types.get(&payload.id) {
        let patch = payload.curtain_patch().minimal(record).restoring(record);
        SetTypeThermalData { id: payload.id.clone(), u_value: patch.u_value, g_value: patch.g_value, visible_transmittance: patch.visible_transmittance, frame_fraction: patch.frame_fraction }
    } else if let Some(record) = base.door_types.get(&payload.id) {
        let patch = payload.door_patch().minimal(record).restoring(record);
        SetTypeThermalData { id: payload.id.clone(), u_value: patch.u_value, g_value: None, visible_transmittance: None, frame_fraction: None }
    } else {
        return Vec::new();
    };
    if restore.u_value.is_none() && restore.g_value.is_none() && restore.visible_transmittance.is_none() && restore.frame_fraction.is_none() {
        return Vec::new();
    }
    vec![Op::from(restore)]
}
