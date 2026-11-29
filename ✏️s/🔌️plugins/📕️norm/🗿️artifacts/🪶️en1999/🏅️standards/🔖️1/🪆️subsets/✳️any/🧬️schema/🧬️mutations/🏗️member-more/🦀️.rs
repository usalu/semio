//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏗️change-member-length/🦀️.rs"]
pub mod change_member_length;
#[path = "../🏗️change-member-support/🦀️.rs"]
pub mod change_member_support;
#[path = "../🏗️change-member-ltb-length/🦀️.rs"]
pub mod change_member_ltb_length;
#[path = "../🏗️change-member-c1/🦀️.rs"]
pub mod change_member_c1;
#[path = "../🏗️change-member-restrained-ltb/🦀️.rs"]
pub mod change_member_restrained_ltb;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the member more mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum MemberMoreMutation {
    ChangeMemberLength(change_member_length::ChangeMemberLength),
    ChangeMemberSupport(change_member_support::ChangeMemberSupport),
    ChangeMemberLtbLength(change_member_ltb_length::ChangeMemberLtbLength),
    ChangeMemberC1(change_member_c1::ChangeMemberC1),
    ChangeMemberRestrainedLtb(change_member_restrained_ltb::ChangeMemberRestrainedLtb),
}
