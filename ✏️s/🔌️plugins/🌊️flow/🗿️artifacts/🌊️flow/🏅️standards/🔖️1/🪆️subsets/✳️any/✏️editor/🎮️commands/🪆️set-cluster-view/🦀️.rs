//! 🪆️ `set-cluster-view`: the cluster level one window shows, with the item and round chosen at each step, so its values are published for exactly that instance.

use crate::{FlowMutation, FlowSnapshot};
use flow::FlowEvalSession;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[derive(semio_framework_value::RetireOwned)]
pub struct SetClusterView {
    pub view_json: String,
}

pub fn handle(_payload: &SetClusterView, _doc: &ArtifactView<'_, FlowSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    Ok(Emit::default())
}
