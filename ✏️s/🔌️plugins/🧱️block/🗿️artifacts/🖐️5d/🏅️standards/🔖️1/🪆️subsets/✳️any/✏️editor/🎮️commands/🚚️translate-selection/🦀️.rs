//! 🚚️ Block 5D play app command — `translate-selection`: the dragged grips moved as one edit, in the plan when the gesture names no selection mode and in the world when it does.

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use crate::entities;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "translateSelection")]
pub struct TranslateSelection {
    #[value(default)]
    pub mode: String,
    #[value(default)]
    pub ids: Vec<String>,
    #[value(default)]
    pub dx: f64,
    #[value(default)]
    pub dy: f64,
    #[value(default)]
    pub dz: f64,
}

pub fn handle(payload: &TranslateSelection, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    let mutations = entities::translate(doc.snapshot, &payload.mode, &payload.ids, [payload.dx, payload.dy, payload.dz]).map_err(|code| Fault::new(FaultOrigin::App, FaultCode::new(code), code.to_string()))?;
    Ok(Emit::mutations(mutations))
}
