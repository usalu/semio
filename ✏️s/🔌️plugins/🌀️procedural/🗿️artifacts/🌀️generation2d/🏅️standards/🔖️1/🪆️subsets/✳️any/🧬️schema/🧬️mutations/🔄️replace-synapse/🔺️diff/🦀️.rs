//! 🔺️ Sparse diff for `ReplaceSynapse`, built directly from `(payload, base)`.
use super::ReplaceSynapse;
use semio_s_artifact_procedural_2d_model::diff::Generation2dDiff;
use semio_s_artifact_procedural_2d_model::diff::Generation2dSynapseModification;
use semio_s_artifact_procedural_2d_model::diff::Generation2dSynapsesDelta;
use semio_s_artifact_procedural_2d_model::diff::Generation2dSynapsePatch;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;
use semio_s_artifact_procedural_2d_model::{closes_cycle, widget_id};
use semio_framework_artifact_flow_flow::SynapseSpec;

//#region 🔖️Diff
/// 🚧️ The refusal of re-addressing an existing synapse to the ends of `synapse`, or nothing when the graph stays acyclic.
pub fn refusal(synapse: &SynapseSpec, base: &Generation2dSnapshot) -> Option<protocol::MutationOutcome<Generation2dDiff>> {
    let held = base.host_snapshot.synapses.iter().find(|entry| entry.id == synapse.id)?;
    if held.from == synapse.from && held.to == synapse.to {
        return None;
    }
    if let Some(missing) = [&synapse.from, &synapse.to].into_iter().find(|end| !base.host_snapshot.widgets.iter().any(|widget| widget_id(widget) == end.as_str())) {
        return Some(protocol::MutationOutcome::error("mutation.target-missing", format!("Widget \"{missing}\" does not exist."), [missing.clone()]));
    }
    if synapse.from == synapse.to {
        return Some(protocol::MutationOutcome::fatal("mutation.invariant", format!("Widget \"{}\" cannot be connected to itself.", synapse.from), [synapse.id.clone()]));
    }
    closes_cycle(&base.host_snapshot, &synapse.from, &synapse.to, &synapse.id).then(|| protocol::MutationOutcome::error("mutation.target-mismatch", format!("Connecting \"{}\" to \"{}\" would create a cycle.", synapse.from, synapse.to), [synapse.id.clone()]))
}

pub fn diff(payload: &ReplaceSynapse, base: &Generation2dSnapshot) -> protocol::MutationOutcome<Generation2dDiff> {
    if !base.host_snapshot.synapses.iter().any(|synapse| synapse.id == payload.synapse.id) {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Synapse \"{}\" does not exist.", payload.synapse.id), [payload.synapse.id.clone()]);
    }
    if let Some(refused) = refusal(&payload.synapse, base) {
        return refused;
    }
    protocol::MutationOutcome::new(Generation2dDiff { synapses: Some(Generation2dSynapsesDelta { modified: vec![Generation2dSynapseModification { id: payload.synapse.id.clone(), patch: Generation2dSynapsePatch(payload.synapse.clone()) }], ..Default::default() }), ..Default::default() })
}
//#endregion 🔖️Diff
