//! 🔄️ Block 5D play app command — `rotate-selection`: the dragged grips turned about their common centre as one edit.

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use crate::entities;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "rotateSelection")]
pub struct RotateSelection {
    #[value(default)]
    pub mode: String,
    #[value(default)]
    pub ids: Vec<String>,
    #[value(default)]
    pub ax: f64,
    #[value(default)]
    pub ay: f64,
    #[value(default)]
    pub az: f64,
    #[value(default)]
    pub angle: f64,
}

pub fn handle(payload: &RotateSelection, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    let mutations = entities::rotate(doc.snapshot, &payload.mode, &payload.ids, [payload.ax, payload.ay, payload.az], payload.angle).map_err(|code| Fault::new(FaultOrigin::App, FaultCode::new(code), code.to_string()))?;
    Ok(Emit::mutations(mutations))
}
