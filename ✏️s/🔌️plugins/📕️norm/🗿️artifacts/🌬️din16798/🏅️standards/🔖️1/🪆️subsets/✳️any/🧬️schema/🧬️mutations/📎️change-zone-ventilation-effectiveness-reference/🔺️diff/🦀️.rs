//! 📎️ `change-zone-ventilation-effectiveness-reference` diff - patches the one optional record of the row with that id; an id the document does not hold is a `mutation.invariant`.

use crate::change_zone_ventilation_effectiveness_reference::ChangeZoneVentilationEffectivenessReference;
use semio_s_artifact_norm_din16798_diff::{Din16798Diff, Din16798ZoneDelta, Din16798ZonePatch};
use semio_s_artifact_norm_din16798_model::Din16798Snapshot;

pub fn diff(payload: &ChangeZoneVentilationEffectivenessReference, base: &Din16798Snapshot) -> protocol::MutationOutcome<Din16798Diff> {
    let Some(row) = base.zones.iter().find(|row| row.id == payload.zone_id) else {
        return protocol::MutationOutcome::fatal("mutation.invariant", "zone not found", Vec::<String>::new());
    };
    if row.ventilation_effectiveness_reference.as_ref() == Some(&payload.new_ventilation_effectiveness_reference) {
        return protocol::MutationOutcome::new(Din16798Diff::default());
    }
    let patch = Din16798ZonePatch { ventilation_effectiveness_reference: Some(payload.new_ventilation_effectiveness_reference.clone()), ..Default::default() };
    protocol::MutationOutcome::new(Din16798Diff { zones: Din16798ZoneDelta::modification(&row.id, patch), ..Default::default() })
}
