//! 🎮️ Related Block3D commands.

pub mod delete_selection {
//! 🗑️ `delete-selection` command: every selected connection point and representation, as one edit.

use crate::selection::delete_mutations;
use crate::refusal::{refusal, SELECTION_EMPTY};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "deleteSelection")]
pub struct DeleteSelection {
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(payload: &DeleteSelection, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    if payload.ids.is_empty() {
        return Err(refusal(SELECTION_EMPTY));
    }
    Ok(Emit::mutations(delete_mutations(doc.snapshot, &payload.ids)))
}

}

pub mod duplicate_selection {
//! 🧬️ `duplicate-selection` command: copies of the selected rows, selected in their place.

use crate::selection::{duplicate, select};
use crate::refusal::{refusal, SELECTION_EMPTY};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "duplicateSelection")]
pub struct DuplicateSelection {
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(payload: &DuplicateSelection, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    if payload.ids.is_empty() {
        return Err(refusal(SELECTION_EMPTY));
    }
    let (mutations, targets) = duplicate(doc.snapshot, &payload.ids);
    let interaction_writes = select(targets);
    Ok(Emit { artifact_mutations: mutations, interaction_writes, ..Default::default() })
}

}

pub mod translate_selection {
//! 🚚️ `translate-selection` command: the selected connection points moved by one step, as one edit.

use crate::selection::translate_mutations;
use crate::refusal::{refusal, SELECTION_EMPTY};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "translateSelection")]
pub struct TranslateSelection {
    #[value(default)]
    pub ids: Vec<String>,
    #[value(default)]
    pub dx: f64,
    #[value(default)]
    pub dy: f64,
    #[value(default)]
    pub dz: f64,
}

pub fn handle(payload: &TranslateSelection, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    if payload.ids.is_empty() {
        return Err(refusal(SELECTION_EMPTY));
    }
    Ok(Emit::mutations(translate_mutations(doc.snapshot, &payload.ids, [payload.dx, payload.dy, payload.dz])))
}

}

pub mod rotate_selection {
//! 🔄️ `rotate-selection` command: the selected connection points turned about their common centre, as one edit.

use crate::refusal::{refusal, SELECTION_EMPTY};
use crate::selection::rotate_mutations;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "rotateSelection")]
pub struct RotateSelection {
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

pub fn handle(payload: &RotateSelection, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    if payload.ids.is_empty() {
        return Err(refusal(SELECTION_EMPTY));
    }
    Ok(Emit::mutations(rotate_mutations(doc.snapshot, &payload.ids, [payload.ax, payload.ay, payload.az], payload.angle)))
}

}

pub mod focus_selection {
//! 🎯️ `focus-selection` command: the camera frames the selected connection points, keeping its viewing direction; with none selected it returns to the block's own pose.

use crate::selection::{focus_camera, viewing_camera};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "focusSelection")]
pub struct FocusSelection {
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(payload: &FocusSelection, doc: &ArtifactView<'_, Block3dSnapshot>, cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    let current = viewing_camera(doc.snapshot, cfg.snapshot.camera.as_ref());
    let camera = focus_camera(doc.snapshot, &payload.ids, &current).unwrap_or_else(|| viewing_camera(doc.snapshot, None));
    Ok(Emit::config(vec![Block3dConfigMutation::SetCamera { camera }]))
}

}
