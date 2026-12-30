//! 🎮️ Related Block5D commands.

pub mod add_grip {
//! 🌱️ 🌱️ Block 5D play app commands command — `add-grip`.

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "addGrip")]
pub struct AddGrip {}

pub fn handle(_payload: &AddGrip, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    Ok(crate::entities::created_emit(crate::entities::create_grip(doc.snapshot)))
}

}

pub mod add_grip_kind {
//! 🔘️ 🔘️ Block 5D play app commands command — `add-grip-kind`.

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "addGripKind")]
pub struct AddGripKind {}

pub fn handle(_payload: &AddGripKind, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    Ok(crate::entities::created_emit(crate::entities::create_grip_kind(doc.snapshot)))
}

}

pub mod remove_grip {
//! ➖️ Block 5D play app command — `remove-grip`.

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "removeGrip")]
pub struct RemoveGrip {
    pub id: String,
}

pub fn handle(payload: &RemoveGrip, _doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    Ok(Emit::mutations(vec![semio_s_artifact_block_5d_mut_grips::delete_grip::delete_grip(payload.id.clone())]))
}

}

pub mod remove_grip_kind {
//! 🗑️ Block 5D play app command — `remove-grip-kind`.

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "removeGripKind")]
pub struct RemoveGripKind {
    pub id: String,
}

pub fn handle(payload: &RemoveGripKind, doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    Ok(Emit::mutations(crate::entities::delete_selection(doc.snapshot, &[format!("{}{}", crate::entities::GRIP_KIND_TARGET, payload.id)])))
}

}

pub mod patch_part_kind {
//! 🏷️ 🏷️ Block 5D play app command command — `patch-part-kind`.

use semio_s_artifact_block_5d_mutations::Block5dMutation;
use semio_s_artifact_block_5d_model::Block5dSnapshot;
use crate::config::{Block5dConfig, Block5dConfigMutation};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_s_artifact_block_5d_mut_part_kind::rename_part_kind::rename_part_kind;
use semio_s_artifact_block_5d_mut_part_kind::change_part_kind_label::change_part_kind_label;
use semio_s_artifact_block_5d_mut_part_kind::change_part_kind_variant::change_part_kind_variant;
use semio_s_artifact_block_5d_mut_part_kind::change_part_kind_description::change_part_kind_description;
use semio_s_artifact_block_5d_mut_part_kind::change_part_kind_icon::change_part_kind_icon;
use semio_s_artifact_block_5d_mut_part_kind::change_part_kind_unit::change_part_kind_unit;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "patchPartKind")]
pub struct PatchPartKind {
    pub field: String,
    pub value: String,
}

pub fn handle(payload: &PatchPartKind, _doc: &ArtifactView<'_, Block5dSnapshot>, _cfg: &ConfigView<'_, Block5dConfig>) -> Result<Emit<Block5dMutation, Block5dConfigMutation>, Fault> {
    let optional = |value: &str| if value.is_empty() { None } else { Some(value.to_string()) };
    let mutation = match payload.field.as_str() {
        "name" => rename_part_kind(payload.value.clone()),
        "label" => change_part_kind_label(payload.value.clone()),
        "variant" => change_part_kind_variant(optional(&payload.value)),
        "description" => change_part_kind_description(payload.value.clone()),
        "icon" => change_part_kind_icon(optional(&payload.value)),
        "unit" => change_part_kind_unit(optional(&payload.value)),
        _ => return Ok(Emit::default()),
    };
    Ok(Emit::mutations(vec![mutation]))
}

}
