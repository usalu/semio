//! 🎮️ Related Block5D commands.

pub mod focus_selection {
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

}

pub mod translate_selection {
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

}

pub mod rotate_selection {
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

}

pub mod delete_selection {
//! 🧹️ Block 5D play app command — `delete-selection`.

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "deleteSelection")]
pub struct DeleteSelection {
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(payload: &DeleteSelection, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    Ok(Emit::mutations(crate::entities::delete_selection(doc.snapshot, &payload.ids)))
}

}

pub mod duplicate_selection {
//! 👯️ Block 5D play app command — `duplicate-selection`.

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "duplicateSelection")]
pub struct DuplicateSelection {
    #[value(default)]
    pub entity: String,
    #[value(default)]
    pub id: String,
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(payload: &DuplicateSelection, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    Ok(if payload.entity.is_empty() {
        crate::entities::created_emit(crate::entities::duplicate_selection(doc.snapshot, &payload.ids))
    } else {
        crate::entities::duplicate(doc.snapshot, &payload.entity, &payload.id).map_or_else(|_| Emit::default(), Emit::mutations)
    })
}

}
