//! 🎮️ Related Block3D commands.

pub mod add_vortex {
//! 🌀️ 🌀️ Block 3D play app commands command — `add-vortex`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::{Block3dSnapshot, Block3dVortexTemplate};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "addVortex")]
pub struct AddVortex {}

pub fn handle(_payload: &AddVortex, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    let vortex_kinds = semio_s_artifact_block_3d_model::vortex_kinds_of(doc.snapshot);
    let Some(vortex_kind_id) = vortex_kinds.first().map(|kind| kind.id.clone()) else {
        return Err(crate::refusal::refusal(crate::refusal::VORTEX_NO_KIND));
    };
    let id = semio_s_artifact_block_3d_schema::next_id(doc.snapshot.vortices.iter().map(|vortex| vortex.id.as_str()), "vortex-");
    let position = doc.snapshot.vortices.last().map_or([0.0, 0.0, 0.0], |vortex| vortex.position);
    let radius = doc.snapshot.vortices.last().map_or(0.3, |vortex| vortex.radius);
    let direction = doc.snapshot.vortices.last().map_or([0.0, 0.0, 1.0], |vortex| vortex.direction);
    let position = crate::selection::free_spot(&mut crate::selection::occupied_spots(&doc.snapshot.vortices), position, direction, radius);
    let interaction_writes = crate::selection::select(vec![(crate::selection::VORTEX, crate::selection::vortex_target(&id))]);
    let vortex = Block3dVortexTemplate { id, vortex_kind: vortex_kind_id, position, direction, radius, label: None };
    Ok(Emit { artifact_mutations: vec![semio_s_artifact_block_3d_mut_vortices::create_vortex::create_vortex(vortex)], interaction_writes, ..Default::default() })
}

}

pub mod add_vortex_kind {
//! 🔘️ 🔘️ Block 3D play app commands command — `add-vortex-kind`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::{Block3dSnapshot, Block3dVortexKind};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "addVortexKind")]
pub struct AddVortexKind {}

pub fn handle(_payload: &AddVortexKind, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    let vortex_kinds = semio_s_artifact_block_3d_model::vortex_kinds_of(doc.snapshot);
    let id = semio_s_artifact_block_3d_schema::next_id(vortex_kinds.iter().map(|kind| kind.id.as_str()), "vortex-kind-");
    let vortex_kind = Block3dVortexKind { id: id.clone(), name: id.clone(), label: id, color: "#888888".into(), default_cable_kind: "cable.link".into() };
    Ok(Emit::mutations(vec![semio_s_artifact_block_3d_mut_vortex_kinds::create_vortex_kind::create_vortex_kind(vortex_kind)]))
}

}

pub mod remove_vortex {
//! ➖️ Block 3D play app command — `remove-vortex`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "removeVortex")]
pub struct RemoveVortex {
    pub id: String,
}

pub fn handle(payload: &RemoveVortex, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    if !doc.snapshot.vortices.iter().any(|vortex| vortex.id == payload.id) {
        return Ok(Emit::default());
    }
    Ok(Emit::mutations(vec![semio_s_artifact_block_3d_mut_vortices::delete_vortex::delete_vortex(payload.id.clone())]))
}

}

pub mod remove_vortex_kind {
//! 🗑️ Block 3D play app command — `remove-vortex-kind`.

use semio_s_artifact_block_3d_mutations::Block3dMutation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "removeVortexKind")]
pub struct RemoveVortexKind {
    pub id: String,
}

pub fn handle(payload: &RemoveVortexKind, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    if !semio_s_artifact_block_3d_model::vortex_kinds_of(doc.snapshot).iter().any(|kind| kind.id == payload.id) {
        return Ok(Emit::default());
    }
    Ok(Emit::mutations(vec![semio_s_artifact_block_3d_mut_vortex_kinds::delete_vortex_kind::delete_vortex_kind(payload.id.clone())]))
}

}

pub mod patch_vortex {
//! 🩺️ `patch-vortex` command: one field of every selected connection point.

use crate::refusal::{refusal, SELECTION_EMPTY, VALUE_INVALID};
use crate::selection::{patch_mutations, patch_value_is_readable};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patchVortex")]
pub struct PatchVortex {
    #[value(default)]
    pub ids: Vec<String>,
    pub field: String,
    #[value(default)]
    pub value: String,
}

pub fn handle(payload: &PatchVortex, doc: &ArtifactView<'_, Block3dSnapshot>, _cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    if payload.ids.is_empty() {
        return Err(refusal(SELECTION_EMPTY));
    }
    if !patch_value_is_readable(&payload.field, &payload.value) {
        return Err(refusal(VALUE_INVALID));
    }
    Ok(Emit::mutations(patch_mutations(doc.snapshot, &payload.ids, &payload.field, &payload.value)))
}

}

pub mod drop_vortex {
//! 🧲️ `drop-vortex` command: a connection point dragged onto a surface takes the hit point and faces along its normal, as one edit.

use crate::selection::drop_mutations;
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_3d_editor_config::{block3d_window_view, Block3dConfig, Block3dConfigMutation};
use semio_s_artifact_block_3d_editor_modes::world::instance_offset_for_representation;
use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_mutations::Block3dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "dropVortex")]
pub struct DropVortex {
    #[value(default)]
    pub window_id: String,
    pub id: String,
    #[value(default)]
    pub object_id: String,
    pub position: [f64; 3],
    pub normal: [f64; 3],
}

pub fn handle(payload: &DropVortex, doc: &ArtifactView<'_, Block3dSnapshot>, cfg: &ConfigView<'_, Block3dConfig>) -> Result<Emit<Block3dMutation, Block3dConfigMutation>, Fault> {
    let view = block3d_window_view(cfg.snapshot, &payload.window_id);
    let offset = instance_offset_for_representation(doc.snapshot, &view, &payload.object_id);
    let position = [0, 1, 2].map(|axis| payload.position[axis] - offset[axis]);
    Ok(Emit::mutations(drop_mutations(doc.snapshot, &payload.id, position, payload.normal)))
}

}
