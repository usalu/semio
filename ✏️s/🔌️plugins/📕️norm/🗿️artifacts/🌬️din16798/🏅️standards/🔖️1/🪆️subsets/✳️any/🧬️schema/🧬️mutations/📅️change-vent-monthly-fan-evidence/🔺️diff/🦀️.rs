//! 🗂️ `change-vent-monthly-fan-evidence` diff - patches the one optional record of the row with that id; an id the document does not hold is a `mutation.invariant`.

use crate::change_vent_monthly_fan_evidence::ChangeVentMonthlyFanEvidence;
use semio_s_artifact_norm_din16798_diff::{Din16798Diff, Din16798VentSystemDelta, Din16798VentSystemPatch};
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

pub fn diff(payload: &ChangeVentMonthlyFanEvidence, base: &Din16798Snapshot) -> protocol::MutationOutcome<Din16798Diff> {
    let Some(row) = base.vent_systems.iter().find(|row| row.id == payload.vent_id) else {
        return protocol::MutationOutcome::fatal("mutation.invariant", "ventilation system not found", Vec::<String>::new());
    };
    if row.monthly_fan_evidence.as_ref() == Some(&payload.new_monthly_fan_evidence) {
        return protocol::MutationOutcome::new(Din16798Diff::default());
    }
    let patch = Din16798VentSystemPatch { monthly_fan_evidence: Some(payload.new_monthly_fan_evidence.clone()), ..Default::default() };
    protocol::MutationOutcome::new(Din16798Diff { vent_systems: Din16798VentSystemDelta::modification(&row.id, patch), ..Default::default() })
}
