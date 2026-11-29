//! 🏗️ EN 1991 construction stages mutation leaves: construction stages, stage activity, stage assumed qk and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏗️change-stage-activity/🦀️.rs"]
pub mod change_stage_activity;
#[path = "../🏗️change-stage-duration-days/🦀️.rs"]
pub mod change_stage_duration_days;
#[path = "../🏗️change-stage-return-years/🦀️.rs"]
pub mod change_stage_return_years;
#[path = "../🏗️change-stage-assumed-qk/🦀️.rs"]
pub mod change_stage_assumed_qk;
#[path = "../🏗️insert-construction-stage/🦀️.rs"]
pub mod insert_construction_stage;
#[path = "../🏗️remove-construction-stage/🦀️.rs"]
pub mod remove_construction_stage;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the construction stages mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum ConstructionStagesMutation {
    ChangeStageActivity(change_stage_activity::ChangeStageActivity),
    ChangeStageDurationDays(change_stage_duration_days::ChangeStageDurationDays),
    ChangeStageReturnYears(change_stage_return_years::ChangeStageReturnYears),
    ChangeStageAssumedQk(change_stage_assumed_qk::ChangeStageAssumedQk),
    InsertConstructionStage(insert_construction_stage::InsertConstructionStage),
    RemoveConstructionStage(remove_construction_stage::RemoveConstructionStage),
}
