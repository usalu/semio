//! 🧽️ `clear-vent-monthly-fan-evidence` diff - raises the clear flag of the row with that id; a zone without the record is a no-op, an id the document does not hold a `mutation.invariant`.

use crate::clear_vent_monthly_fan_evidence::ClearVentMonthlyFanEvidence;
use semio_s_artifact_norm_din16798_diff::{Din16798Diff, Din16798VentSystemDelta, Din16798VentSystemPatch};
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

pub fn diff(payload: &ClearVentMonthlyFanEvidence, base: &Din16798Snapshot) -> protocol::MutationOutcome<Din16798Diff> {
    let Some(row) = base.vent_systems.iter().find(|row| row.id == payload.vent_id) else {
        return protocol::MutationOutcome::fatal("mutation.invariant", "ventilation system not found", Vec::<String>::new());
    };
    if row.monthly_fan_evidence.is_none() {
        return protocol::MutationOutcome::new(Din16798Diff::default());
    }
    let patch = Din16798VentSystemPatch { clear_monthly_fan_evidence: Some(true), ..Default::default() };
    protocol::MutationOutcome::new(Din16798Diff { vent_systems: Din16798VentSystemDelta::modification(&row.id, patch), ..Default::default() })
}
