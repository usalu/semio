//! ↩️ `change-vent-monthly-fan-evidence` inverse.
use crate::change_vent_monthly_fan_evidence::ChangeVentMonthlyFanEvidence;
use crate::clear_vent_monthly_fan_evidence::ClearVentMonthlyFanEvidence;
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

pub fn inverse<Op>(payload: &ChangeVentMonthlyFanEvidence, base: &Din16798Snapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> where Op: From<crate::change_vent_monthly_fan_evidence::ChangeVentMonthlyFanEvidence> + From<crate::clear_vent_monthly_fan_evidence::ClearVentMonthlyFanEvidence> {
    let Some(row) = base.vent_systems.iter().find(|row| row.id == payload.vent_id) else { return Ok(Vec::new()); };
    Ok(vec![match &row.monthly_fan_evidence {
        Some(previous) => Op::from(ChangeVentMonthlyFanEvidence { vent_id: payload.vent_id.clone(), new_monthly_fan_evidence: previous.clone() }),
        None => Op::from(ClearVentMonthlyFanEvidence { vent_id: payload.vent_id.clone() }),
    }])
}
