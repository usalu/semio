//! ↩️ `clear-zone-ventilation-effectiveness-reference` inverse.
use crate::change_zone_ventilation_effectiveness_reference::ChangeZoneVentilationEffectivenessReference;
use crate::clear_zone_ventilation_effectiveness_reference::ClearZoneVentilationEffectivenessReference;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

pub fn inverse<Op>(payload: &ClearZoneVentilationEffectivenessReference, base: &Din16798Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_zone_ventilation_effectiveness_reference::ChangeZoneVentilationEffectivenessReference> + From<crate::clear_zone_ventilation_effectiveness_reference::ClearZoneVentilationEffectivenessReference> {
    let Some(row) = base.zones.iter().find(|row| row.id == payload.zone_id) else { return Ok(Vec::new()); };
    Ok(row.ventilation_effectiveness_reference.iter().map(|previous| Op::from(ChangeZoneVentilationEffectivenessReference { zone_id: payload.zone_id.clone(), new_ventilation_effectiveness_reference: previous.clone() })).collect())
}
