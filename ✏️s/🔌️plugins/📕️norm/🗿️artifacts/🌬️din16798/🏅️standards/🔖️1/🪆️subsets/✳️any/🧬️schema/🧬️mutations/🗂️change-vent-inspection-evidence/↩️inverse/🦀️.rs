//! ↩️ `change-vent-inspection-evidence` inverse.
use crate::change_vent_inspection_evidence::ChangeVentInspectionEvidence;
use crate::clear_vent_inspection_evidence::ClearVentInspectionEvidence;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

pub fn inverse<Op>(payload: &ChangeVentInspectionEvidence, base: &Din16798Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_vent_inspection_evidence::ChangeVentInspectionEvidence> + From<crate::clear_vent_inspection_evidence::ClearVentInspectionEvidence> {
    let Some(row) = base.vent_systems.iter().find(|row| row.id == payload.vent_id) else { return Ok(Vec::new()); };
    Ok(vec![match &row.inspection_evidence {
        Some(previous) => Op::from(ChangeVentInspectionEvidence { vent_id: payload.vent_id.clone(), new_inspection_evidence: previous.clone() }),
        None => Op::from(ClearVentInspectionEvidence { vent_id: payload.vent_id.clone() }),
    }])
}
