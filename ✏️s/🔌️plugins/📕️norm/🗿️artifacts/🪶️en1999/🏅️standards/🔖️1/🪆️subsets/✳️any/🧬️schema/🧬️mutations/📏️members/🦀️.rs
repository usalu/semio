//! 📏️ EN 1999 members mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔩change-bolt-count/🦀️.rs"]
pub mod change_bolt_count;
#[path = "../⚗️change-material-designation/🦀️.rs"]
pub mod change_material_designation;
#[path = "../📏️change-member-buckling-length/🦀️.rs"]
pub mod change_member_buckling_length;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1999_mut_members_more::{change_member_m_y_ed, change_member_n_ed, change_plate_thickness, change_weld_throat, remove_member, insert_member};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the members mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum MembersMutation {
    ChangeMemberBucklingLength(change_member_buckling_length::ChangeMemberBucklingLength),
    ChangeMaterialDesignation(change_material_designation::ChangeMaterialDesignation),
    ChangeBoltCount(change_bolt_count::ChangeBoltCount),
}
