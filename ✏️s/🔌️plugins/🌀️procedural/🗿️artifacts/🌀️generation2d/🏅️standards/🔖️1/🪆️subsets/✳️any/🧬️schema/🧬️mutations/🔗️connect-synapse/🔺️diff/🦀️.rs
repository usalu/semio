//! 🔺️ Sparse diff builder for `ConnectSynapse` — a real id-keyed upsert into the fixture's synapse
//! collection helper (never a whole-snapshot capture).

use semio_s_artifact_procedural_2d_model::diff::Generation2dDiff;
use semio_s_artifact_procedural_2d_model::diff::Generation2dSynapsesDelta;
use semio_framework_artifact_flow_flow::SynapseSpec;
use semio_s_artifact_procedural_2d_model::{closes_cycle, widget_id};
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;

/// 🚧️ The refusal of wiring `synapse` into the graph of `base`, or nothing when the wire may be added.
pub fn refusal(synapse: &SynapseSpec, base: &Generation2dSnapshot) -> Option<protocol::MutationOutcome<Generation2dDiff>> {
    if base.host_snapshot.synapses.iter().any(|entry| entry.id == synapse.id) {
        return Some(protocol::MutationOutcome::fatal("mutation.duplicate-id", format!("A synapse with id \"{}\" already exists.", synapse.id), [synapse.id.clone()]));
    }
    if !base.host_snapshot.widgets.iter().any(|widget| widget_id(widget) == synapse.from) {
        return Some(protocol::MutationOutcome::error("mutation.target-missing", format!("Source widget \"{}\" does not exist.", synapse.from), [synapse.from.clone()]));
    }
    if !base.host_snapshot.widgets.iter().any(|widget| widget_id(widget) == synapse.to) {
        return Some(protocol::MutationOutcome::error("mutation.target-missing", format!("Target widget \"{}\" does not exist.", synapse.to), [synapse.to.clone()]));
    }
    if synapse.from == synapse.to {
        return Some(protocol::MutationOutcome::fatal("mutation.invariant", format!("Widget \"{}\" cannot be connected to itself.", synapse.from), [synapse.id.clone()]));
    }
    if base.host_snapshot.synapses.iter().any(|entry| entry.from == synapse.from && entry.from_port == synapse.from_port && entry.to == synapse.to && entry.to_port == synapse.to_port) {
        return Some(protocol::MutationOutcome::empty().warning("mutation.no-op", format!("\"{}\" is already connected to \"{}\"; parallel synapses are not allowed.", synapse.from, synapse.to)));
    }
    if closes_cycle(&base.host_snapshot, &synapse.from, &synapse.to, &synapse.id) {
        return Some(protocol::MutationOutcome::error("mutation.target-mismatch", format!("Connecting \"{}\" to \"{}\" would create a cycle.", synapse.from, synapse.to), [synapse.id.clone()]));
    }
    None
}

pub fn diff(payload: &super::ConnectSynapse, base: &Generation2dSnapshot) -> protocol::MutationOutcome<Generation2dDiff> {
    if let Some(refused) = refusal(&payload.synapse, base) {
        return refused;
    }
    let at = payload.index.min(base.host_snapshot.synapses.len());
    protocol::MutationOutcome::new(Generation2dDiff { synapses: Some(Generation2dSynapsesDelta::insertion(at, payload.synapse.clone())), ..Default::default() })
}
