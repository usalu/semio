//! 🔗 EN 1991 tie runs position mutation leaves: tie run kind, tie run provided force, tie run x and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔗️change-tie-run-kind/🦀️.rs"]
pub mod change_tie_run_kind;
#[path = "../🔗️change-tie-run-x/🦀️.rs"]
pub mod change_tie_run_x;
#[path = "../🔗️change-tie-run-y/🦀️.rs"]
pub mod change_tie_run_y;
#[path = "../🔗️change-tie-run-provided-force/🦀️.rs"]
pub mod change_tie_run_provided_force;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the tie runs position mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum TieRunsPositionMutation {
    ChangeTieRunKind(change_tie_run_kind::ChangeTieRunKind),
    ChangeTieRunX(change_tie_run_x::ChangeTieRunX),
    ChangeTieRunY(change_tie_run_y::ChangeTieRunY),
    ChangeTieRunProvidedForce(change_tie_run_provided_force::ChangeTieRunProvidedForce),
}
