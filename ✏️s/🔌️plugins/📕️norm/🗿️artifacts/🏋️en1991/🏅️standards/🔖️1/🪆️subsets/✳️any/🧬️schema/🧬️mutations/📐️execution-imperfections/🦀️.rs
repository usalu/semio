//! 📐 EN 1991 execution imperfections mutation leaves: imperfection, imperfection assumed force, imperfection height and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📐️change-imperfection-height/🦀️.rs"]
pub mod change_imperfection_height;
#[path = "../📐️change-imperfection-tolerance/🦀️.rs"]
pub mod change_imperfection_tolerance;
#[path = "../📐️change-imperfection-vertical-load/🦀️.rs"]
pub mod change_imperfection_vertical_load;
#[path = "../📐️change-imperfection-x/🦀️.rs"]
pub mod change_imperfection_x;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1991_mut_execution_more::{change_imperfection_y, change_imperfection_assumed_force, insert_imperfection, remove_imperfection};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the execution imperfections mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum ExecutionImperfectionsMutation {
    ChangeImperfectionHeight(change_imperfection_height::ChangeImperfectionHeight),
    ChangeImperfectionTolerance(change_imperfection_tolerance::ChangeImperfectionTolerance),
    ChangeImperfectionVerticalLoad(change_imperfection_vertical_load::ChangeImperfectionVerticalLoad),
    ChangeImperfectionX(change_imperfection_x::ChangeImperfectionX),
}
