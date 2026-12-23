//! 🧊️ `set-preview-mesh`: how the preview draws meshes (solid, wireframe, both) and how finely it tessellates them (automatic, coarse, fine).

use crate::{FlowMutation, FlowSnapshot};
use flow::FlowEvalSession;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[derive(semio_framework_value::RetireOwned)]
pub struct SetPreviewMesh {
    #[value(default)]
    pub display: Option<String>,
    #[value(default)]
    pub quality: Option<String>,
}

pub fn handle(_payload: &SetPreviewMesh, _doc: &ArtifactView<'_, FlowSnapshot>, _cfg: &ConfigView<'_, NoConfig>, _session: &mut FlowEvalSession) -> Result<Emit<FlowMutation, NoConfigMutation>, Fault> {
    Ok(Emit::default())
}
