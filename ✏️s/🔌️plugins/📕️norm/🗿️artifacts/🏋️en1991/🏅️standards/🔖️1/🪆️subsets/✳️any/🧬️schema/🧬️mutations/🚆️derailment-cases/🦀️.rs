//! 🚆 EN 1991 derailment cases mutation leaves: derailment, derailment assumed force, derailment design force x and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🚆️change-derailment-distance/🦀️.rs"]
pub mod change_derailment_distance;
#[path = "../🚆️change-derailment-design-force-x/🦀️.rs"]
pub mod change_derailment_design_force_x;
#[path = "../🚆️change-derailment-design-force-y/🦀️.rs"]
pub mod change_derailment_design_force_y;
#[path = "../🚆️change-derailment-x/🦀️.rs"]
pub mod change_derailment_x;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1991_mut_derailment_cases_more::{change_derailment_y, change_derailment_assumed_force, insert_derailment, remove_derailment};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the derailment cases mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum DerailmentCasesMutation {
    ChangeDerailmentDistance(change_derailment_distance::ChangeDerailmentDistance),
    ChangeDerailmentDesignForceX(change_derailment_design_force_x::ChangeDerailmentDesignForceX),
    ChangeDerailmentDesignForceY(change_derailment_design_force_y::ChangeDerailmentDesignForceY),
    ChangeDerailmentX(change_derailment_x::ChangeDerailmentX),
}
