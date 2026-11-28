//! 🏢️ EN 1993 row mutation leaves: storey, restraint, built-up-member.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕️insert-storey/🦀️.rs"]
pub mod insert_storey;
#[path = "../➖️remove-storey/🦀️.rs"]
pub mod remove_storey;
#[path = "../➕️insert-restraint/🦀️.rs"]
pub mod insert_restraint;
#[path = "../➖️remove-restraint/🦀️.rs"]
pub mod remove_restraint;
#[path = "../➕️insert-built-up-member/🦀️.rs"]
pub mod insert_built_up_member;
#[path = "../➖️remove-built-up-member/🦀️.rs"]
pub mod remove_built_up_member;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🏢️frame-rows` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum FrameRowsMutation {
    InsertStorey(insert_storey::InsertStorey),
    RemoveStorey(remove_storey::RemoveStorey),
    InsertRestraint(insert_restraint::InsertRestraint),
    RemoveRestraint(remove_restraint::RemoveRestraint),
    InsertBuiltUpMember(insert_built_up_member::InsertBuiltUpMember),
    RemoveBuiltUpMember(remove_built_up_member::RemoveBuiltUpMember),
}
//#endregion 🔖️Group
