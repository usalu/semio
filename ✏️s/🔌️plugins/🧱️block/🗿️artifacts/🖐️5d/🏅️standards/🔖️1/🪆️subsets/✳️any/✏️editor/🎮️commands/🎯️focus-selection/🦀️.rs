//! 🎯️ Block 5D play app command — `focus-selection`: the world camera frames the selected grips, or all grips when none is selected.

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use crate::entities;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "focusSelection")]
pub struct FocusSelection {
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(payload: &FocusSelection, doc: &ArtifactView<'_, Block5dSnapshot>, cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    let mut current = cfg.snapshot.camera.clone().unwrap_or_else(|| doc.snapshot.camera3d.clone());
    if cfg.snapshot.camera.is_none() {
        current.zoom = 1.0;
    }
    let camera = entities::focus_camera(doc.snapshot, &payload.ids, &current).ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new(entities::REFUSAL_EMPTY_SELECTION), entities::REFUSAL_EMPTY_SELECTION.to_string()))?;
    Ok(Emit::config(vec![Block5dConfigMutation::SetCamera { camera }]))
}
