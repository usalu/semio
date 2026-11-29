//! 🔗 EN 1991 tie runs loading mutation leaves: tie run dead load, tie run imposed load, tie run psi and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔗️change-tie-run-spacing/🦀️.rs"]
pub mod change_tie_run_spacing;
#[path = "../🔗️change-tie-run-span/🦀️.rs"]
pub mod change_tie_run_span;
#[path = "../🔗️change-tie-run-dead-load/🦀️.rs"]
pub mod change_tie_run_dead_load;
#[path = "../🔗️change-tie-run-imposed-load/🦀️.rs"]
pub mod change_tie_run_imposed_load;
#[path = "../🔗️change-tie-run-psi/🦀️.rs"]
pub mod change_tie_run_psi;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the tie runs loading mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum TieRunsLoadingMutation {
    ChangeTieRunSpacing(change_tie_run_spacing::ChangeTieRunSpacing),
    ChangeTieRunSpan(change_tie_run_span::ChangeTieRunSpan),
    ChangeTieRunDeadLoad(change_tie_run_dead_load::ChangeTieRunDeadLoad),
    ChangeTieRunImposedLoad(change_tie_run_imposed_load::ChangeTieRunImposedLoad),
    ChangeTieRunPsi(change_tie_run_psi::ChangeTieRunPsi),
}
