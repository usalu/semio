//! 🔺️ `specify-dhw-system` sparse diff.

use crate::specify_dhw_system::SpecifyDhwSystem;
use semio_s_artifact_norm_din18599_model::Din18599Snapshot;
use semio_s_artifact_norm_din18599_diff::{Din18599Diff, Din18599DhwPatch};

pub fn diff(payload: &SpecifyDhwSystem, base: &Din18599Snapshot) -> protocol::MutationOutcome<Din18599Diff> {

    if base.dhw == payload.new_dhw {
        return protocol::MutationOutcome::empty().warning("mutation.no-op", "dhw already has this value.");
    }
    let (old, new) = (&base.dhw, &payload.new_dhw);
    protocol::MutationOutcome::new(Din18599Diff {
        dhw: Some(Din18599DhwPatch {
            dwelling_count: (old.dwelling_count != new.dwelling_count).then_some(new.dwelling_count),
            specific_demand_kwh_person_a: (old.specific_demand_kwh_person_a != new.specific_demand_kwh_person_a).then(|| new.specific_demand_kwh_person_a.clone()),
            storage_loss_kwh_a: (old.storage_loss_kwh_a != new.storage_loss_kwh_a).then(|| new.storage_loss_kwh_a.clone()),
            distribution_loss_kwh_a: (old.distribution_loss_kwh_a != new.distribution_loss_kwh_a).then(|| new.distribution_loss_kwh_a.clone()),
            energy_carrier: (old.energy_carrier != new.energy_carrier).then(|| new.energy_carrier.clone()),
        }),
        ..Default::default()
    }.following(base))
}
