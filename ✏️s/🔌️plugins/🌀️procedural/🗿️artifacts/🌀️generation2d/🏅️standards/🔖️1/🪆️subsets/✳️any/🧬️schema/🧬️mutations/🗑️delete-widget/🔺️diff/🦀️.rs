//! 🔺️ Sparse diff builder for `DeleteWidget` — a real id-keyed removal from the fixture's widget
//! collection together with every synapse it carries (never a whole-snapshot capture).

use semio_s_artifact_procedural_2d_model::diff::Generation2dDiff;
use semio_s_artifact_procedural_2d_model::diff::{Generation2dSynapseRemoval, Generation2dSynapsesDelta, Generation2dWidgetsDelta};
use semio_s_artifact_procedural_2d_model::widget_id;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;

/// 🧾️ The most synapses one delete cascades: the `x-semio-inverse-rows` bound of the leaf schema less the widget row.
pub const MAXIMUM_CASCADED_SYNAPSES: usize = 1024;

pub fn diff(payload: &super::DeleteWidget, base: &Generation2dSnapshot) -> protocol::MutationOutcome<Generation2dDiff> {
    let Some(index) = base.host_snapshot.widgets.iter().position(|widget| widget_id(widget) == payload.id) else {
        return protocol::MutationOutcome::error("mutation.target-missing", format!("Widget \"{}\" does not exist.", payload.id), [payload.id.clone()]);
    };
    let cascaded: Vec<Generation2dSynapseRemoval> = base.host_snapshot.synapses.iter().enumerate().filter(|(_, synapse)| synapse.from == payload.id || synapse.to == payload.id).map(|(index, synapse)| Generation2dSynapseRemoval { id: synapse.id.clone(), index }).collect();
    if cascaded.len() > MAXIMUM_CASCADED_SYNAPSES {
        return protocol::MutationOutcome::error("mutation.target-referenced", format!("Widget \"{}\" carries more than {MAXIMUM_CASCADED_SYNAPSES} synapses; disconnect some first.", payload.id), [payload.id.clone()]);
    }
    let ids: Vec<String> = cascaded.iter().map(|removal| removal.id.clone()).collect();
    let synapses = (!cascaded.is_empty()).then(|| Generation2dSynapsesDelta { removed: cascaded, ..Default::default() });
    let outcome = protocol::MutationOutcome::new(Generation2dDiff { widgets: Some(Generation2dWidgetsDelta::removal(&base.host_snapshot.widgets, index)), synapses, ..Default::default() });
    if ids.is_empty() {
        outcome
    } else {
        outcome.info("mutation.cascade", format!("Deleting widget \"{}\" also removes {} connected synapse(s): {}.", payload.id, ids.len(), ids.join(", ")))
    }
}
