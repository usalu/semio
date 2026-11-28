//! 📏️ EN 1993 member mutation leaves: label, member type, section id and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📏️change-member-label/🦀️.rs"]
pub mod change_member_label;
#[path = "../📏️change-member-member-type/🦀️.rs"]
pub mod change_member_member_type;
#[path = "../📏️change-member-section-id/🦀️.rs"]
pub mod change_member_section_id;
#[path = "../📏️change-member-material-id/🦀️.rs"]
pub mod change_member_material_id;
#[path = "../📏️change-member-length/🦀️.rs"]
pub mod change_member_length;
#[path = "../📏️change-member-buckling-length-y/🦀️.rs"]
pub mod change_member_buckling_length_y;
#[path = "../📏️change-member-buckling-length-z/🦀️.rs"]
pub mod change_member_buckling_length_z;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `📏️member` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum MemberMutation {
    ChangeMemberLabel(change_member_label::ChangeMemberLabel),
    ChangeMemberMemberType(change_member_member_type::ChangeMemberMemberType),
    ChangeMemberSectionId(change_member_section_id::ChangeMemberSectionId),
    ChangeMemberMaterialId(change_member_material_id::ChangeMemberMaterialId),
    ChangeMemberLength(change_member_length::ChangeMemberLength),
    ChangeMemberBucklingLengthY(change_member_buckling_length_y::ChangeMemberBucklingLengthY),
    ChangeMemberBucklingLengthZ(change_member_buckling_length_z::ChangeMemberBucklingLengthZ),
}
//#endregion 🔖️Group
