//! 🏗️ EN 1999 member mutation leaves: buckling length y, buckling length t.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏗️change-member-buckling-length-y/🦀️.rs"]
pub mod change_member_buckling_length_y;
#[path = "../🏗️change-member-buckling-length-t/🦀️.rs"]
pub mod change_member_buckling_length_t;
#[path = "../🏗️change-member-section-id/🦀️.rs"]
pub mod change_member_section_id;
#[path = "../🏗️change-member-material-id/🦀️.rs"]
pub mod change_member_material_id;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1999_mut_member_more::{change_member_length, change_member_support, change_member_ltb_length, change_member_c1, change_member_restrained_ltb};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the member mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum MemberMutation {
    ChangeMemberSectionId(change_member_section_id::ChangeMemberSectionId),
    ChangeMemberMaterialId(change_member_material_id::ChangeMemberMaterialId),
    ChangeMemberBucklingLengthY(change_member_buckling_length_y::ChangeMemberBucklingLengthY),
    ChangeMemberBucklingLengthT(change_member_buckling_length_t::ChangeMemberBucklingLengthT),
}
