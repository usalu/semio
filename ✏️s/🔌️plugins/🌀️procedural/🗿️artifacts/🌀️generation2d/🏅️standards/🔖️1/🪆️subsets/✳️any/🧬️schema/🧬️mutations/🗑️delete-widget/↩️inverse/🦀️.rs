//! ↩️ Inverse for `DeleteWidget` — recreates the removed widget and reconnects every synapse it carried, each at its captured
//! BASE index, or nothing when the delete was refused. Rows are stored reversed: the widget is recreated first, then the synapses
//! in ascending index order.

use crate::create_widget;
use semio_s_artifact_procedural_2d_mut_synapses::connect_synapse;
use semio_s_artifact_procedural_2d_mut_synapses::connect_synapse::ConnectSynapse;

use semio_s_artifact_procedural_2d_model::widget_id;
use semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot;

pub fn inverse<Op: From<crate::create_widget::CreateWidget> + From<ConnectSynapse>>(payload: &super::DeleteWidget, base: &Generation2dSnapshot) -> Result<Vec<Op>, semio_framework_value::ValueError> {
    Ok((|| {
    let Some(index) = base.host_snapshot.widgets.iter().position(|widget| widget_id(widget) == payload.id) else {
        return Vec::new();
    };
    let carried: Vec<(usize, _)> = base.host_snapshot.synapses.iter().enumerate().filter(|(_, synapse)| synapse.from == payload.id || synapse.to == payload.id).collect();
    if carried.len() > crate::delete_widget::diff::MAXIMUM_CASCADED_SYNAPSES {
        return Vec::new();
    }
    let mut rows: Vec<Op> = carried.into_iter().rev().map(|(at, synapse)| connect_synapse(at, synapse.clone())).collect();
    rows.push(create_widget(index, base.host_snapshot.widgets[index].clone()));
    rows

    })())
}
