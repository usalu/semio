//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⤴️change-member-my-ed/🦀️.rs"]
pub mod change_member_m_y_ed;
#[path = "../🏋️change-member-n-ed/🦀️.rs"]
pub mod change_member_n_ed;
#[path = "../🧱change-plate-thickness/🦀️.rs"]
pub mod change_plate_thickness;
#[path = "../🔥️change-weld-throat/🦀️.rs"]
pub mod change_weld_throat;
#[path = "../➖remove-member/🦀️.rs"]
pub mod remove_member;
#[path = "../➕insert-member/🦀️.rs"]
pub mod insert_member;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the members more mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum MembersMoreMutation {
    InsertMember(insert_member::InsertMember),
    RemoveMember(remove_member::RemoveMember),
    ChangeMemberNEd(change_member_n_ed::ChangeMemberNEd),
    ChangeMemberMYEd(change_member_m_y_ed::ChangeMemberMYEd),
    ChangePlateThickness(change_plate_thickness::ChangePlateThickness),
    ChangeWeldThroat(change_weld_throat::ChangeWeldThroat),
}
