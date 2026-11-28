//! 📏️ EN 1993 member mutation leaves: ltb length, ltb restraint spacing, load application and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📏️change-member-ltb-length/🦀️.rs"]
pub mod change_member_ltb_length;
#[path = "../📏️change-member-ltb-rest-spacing/🦀️.rs"]
pub mod change_member_ltb_rest_spacing;
#[path = "../📏️change-member-load-application/🦀️.rs"]
pub mod change_member_load_application;
#[path = "../📏️change-member-end-moment-ratio-psi/🦀️.rs"]
pub mod change_member_end_moment_ratio_psi;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_member_ltb_more::{change_member_moment_diagram, change_member_defl_limit_ratio, change_member_analysis, change_member_stainless_forming};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `📏️member-ltb` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum MemberLtbMutation {
    ChangeMemberLtbLength(change_member_ltb_length::ChangeMemberLtbLength),
    ChangeMemberLtbRestSpacing(change_member_ltb_rest_spacing::ChangeMemberLtbRestSpacing),
    ChangeMemberLoadApplication(change_member_load_application::ChangeMemberLoadApplication),
    ChangeMemberEndMomentRatioPsi(change_member_end_moment_ratio_psi::ChangeMemberEndMomentRatioPsi),
}
//#endregion 🔖️Group
