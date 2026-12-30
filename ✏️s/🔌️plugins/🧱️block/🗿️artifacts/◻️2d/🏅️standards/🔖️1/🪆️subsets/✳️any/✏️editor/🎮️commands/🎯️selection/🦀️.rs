pub mod translate_selection {
//! 🚚️ `translateSelection` command: the dragged handles moved by a canvas offset, as one edit.

use crate::config::{Block2dConfig, Block2dConfigMutation};
use crate::edits::{answer};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_artifact_block_2d_mutations::Block2dMutation;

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
    pub free: bool,
}

pub fn handle(payload: &TranslateSelection, doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>) -> Result<Emit<Block2dMutation, Block2dConfigMutation>, Fault> {
    Ok(answer(crate::edits::translate(doc.snapshot, &payload.ids, payload.dx, payload.dy, payload.free), ""))
}

}

pub mod rotate_selection {
//! 🔄️ `rotateSelection` command: the turned handles rotated around the centre, as one edit.

use crate::config::{Block2dConfig, Block2dConfigMutation};
use crate::edits::{answer};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_artifact_block_2d_mutations::Block2dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "rotateSelection")]
pub struct RotateSelection {
    #[value(default)]
    pub ids: Vec<String>,
    #[value(default)]
    pub angle: f64,
}

pub fn handle(payload: &RotateSelection, doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>) -> Result<Emit<Block2dMutation, Block2dConfigMutation>, Fault> {
    Ok(answer(crate::edits::rotate(doc.snapshot, &payload.ids, payload.angle), ""))
}

}

pub mod delete_selection {
//! 🧹️ `deleteSelection` command: the selected handles and handle kinds deleted with what references them.

use crate::config::{Block2dConfig, Block2dConfigMutation};
use crate::edits::{answer, Selection};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_artifact_block_2d_mutations::Block2dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "deleteSelection")]
pub struct DeleteSelection {
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(payload: &DeleteSelection, doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>) -> Result<Emit<Block2dMutation, Block2dConfigMutation>, Fault> {
    Ok(answer(crate::edits::delete_selection(doc.snapshot, &Selection::of(&payload.ids)), ""))
}

}

pub mod duplicate_selection {
//! 👯️ `duplicateSelection` command: the selected handles and handle kinds duplicated.

use crate::config::{Block2dConfig, Block2dConfigMutation};
use crate::edits::{answer, Selection};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault};
use semio_s_artifact_block_2d_model::Block2dSnapshot;
use semio_s_artifact_block_2d_mutations::Block2dMutation;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "duplicateSelection")]
pub struct DuplicateSelection {
    #[value(default)]
    pub ids: Vec<String>,
}

pub fn handle(payload: &DuplicateSelection, doc: &ArtifactView<'_, Block2dSnapshot>, _cfg: &ConfigView<'_, Block2dConfig>) -> Result<Emit<Block2dMutation, Block2dConfigMutation>, Fault> {
    Ok(answer(crate::edits::duplicate_selection(doc.snapshot, &Selection::of(&payload.ids)), ""))
}

}
