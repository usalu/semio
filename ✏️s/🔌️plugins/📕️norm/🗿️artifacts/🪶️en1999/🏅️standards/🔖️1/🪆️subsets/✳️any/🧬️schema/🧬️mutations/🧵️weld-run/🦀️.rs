//! 🧵️ EN 1999 weld run mutation leaves: member id, element id, start and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧵️change-weld-run-member-id/🦀️.rs"]
pub mod change_weld_run_member_id;
#[path = "../🧵️change-weld-run-element-id/🦀️.rs"]
pub mod change_weld_run_element_id;
#[path = "../🧵️change-weld-run-start/🦀️.rs"]
pub mod change_weld_run_start;
#[path = "../🧵️change-weld-run-length/🦀️.rs"]
pub mod change_weld_run_length;
#[path = "../🧵️change-weld-run-offset/🦀️.rs"]
pub mod change_weld_run_offset;
#[path = "../🧵️change-weld-run-throat/🦀️.rs"]
pub mod change_weld_run_throat;
#[path = "../🧵️change-weld-run-process/🦀️.rs"]
pub mod change_weld_run_process;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the weld run mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum WeldRunMutation {
    ChangeWeldRunMemberId(change_weld_run_member_id::ChangeWeldRunMemberId),
    ChangeWeldRunElementId(change_weld_run_element_id::ChangeWeldRunElementId),
    ChangeWeldRunStart(change_weld_run_start::ChangeWeldRunStart),
    ChangeWeldRunLength(change_weld_run_length::ChangeWeldRunLength),
    ChangeWeldRunOffset(change_weld_run_offset::ChangeWeldRunOffset),
    ChangeWeldRunThroat(change_weld_run_throat::ChangeWeldRunThroat),
    ChangeWeldRunProcess(change_weld_run_process::ChangeWeldRunProcess),
}
