//! 🗂️ `change-vent-inspection-evidence` diff - patches the one optional record of the row with that id; an id the document does not hold is a `mutation.invariant`.

use crate::change_vent_inspection_evidence::ChangeVentInspectionEvidence;
use semio_s_artifact_norm_din16798_diff::{Din16798Diff, Din16798VentSystemDelta, Din16798VentSystemPatch};
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

pub fn diff(payload: &ChangeVentInspectionEvidence, base: &Din16798Snapshot) -> protocol::MutationOutcome<Din16798Diff> {
    let Some(row) = base.vent_systems.iter().find(|row| row.id == payload.vent_id) else {
        return protocol::MutationOutcome::fatal("mutation.invariant", "ventilation system not found", Vec::<String>::new());
    };
    let e = &payload.new_inspection_evidence;
    if !["unknown", "noneAvailable", "availableUnassessed", "reviewed"].contains(&e.original_documents.as_str()) || !["unknown", "noneKnown", "noneAvailable", "availableUnassessed", "reviewed"].contains(&e.subsequent_alterations.as_str()) { return protocol::MutationOutcome::fatal("mutation.invariant", "invalid documentation state", Vec::<String>::new()); }
    if [e.supply_airflow_m3_h, e.extract_airflow_m3_h].into_iter().flatten().any(|value| !value.is_finite() || value < 0.0) { return protocol::MutationOutcome::fatal("mutation.invariant", "invalid directional airflow", Vec::<String>::new()); }
    if e.fan_power_kw.is_some_and(|value| !value.is_finite() || value < 0.0) { return protocol::MutationOutcome::fatal("mutation.invariant", "invalid fan electrical power", Vec::<String>::new()); }
    if row.inspection_evidence.as_ref() == Some(&payload.new_inspection_evidence) {
        return protocol::MutationOutcome::new(Din16798Diff::default());
    }
    let patch = Din16798VentSystemPatch { inspection_evidence: Some(payload.new_inspection_evidence.clone()), ..Default::default() };
    protocol::MutationOutcome::new(Din16798Diff { vent_systems: Din16798VentSystemDelta::modification(&row.id, patch), ..Default::default() })
}
