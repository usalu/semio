//! 🔄️ EN 1999 fatigue detail mutation leaves: member id, detail category, delta sigma c and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔄️change-fatigue-member-id/🦀️.rs"]
pub mod change_fatigue_member_id;
#[path = "../🔄️change-fatigue-detail-category/🦀️.rs"]
pub mod change_fatigue_detail_category;
#[path = "../🔄️change-fatigue-delta-sigma-c/🦀️.rs"]
pub mod change_fatigue_delta_sigma_c;
#[path = "../🔄️change-fatigue-delta-sigma-ed/🦀️.rs"]
pub mod change_fatigue_delta_sigma_ed;
#[path = "../🔄️change-fatigue-n-cycles/🦀️.rs"]
pub mod change_fatigue_n_cycles;
#[path = "../🔄️change-fatigue-m1/🦀️.rs"]
pub mod change_fatigue_m1;
#[path = "../🔄️change-fatigue-m2/🦀️.rs"]
pub mod change_fatigue_m2;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1999_diff::En1999Diff;
use semio_s_artifact_norm_en1999_model::En1999Snapshot;

/// 🧩️ Dispatch for the fatigue detail mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1999Snapshot, diff = En1999Diff, schema = "norm.en1999", reference = En1999Snapshot, reference_diff = En1999Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum FatigueDetailMutation {
    ChangeFatigueMemberId(change_fatigue_member_id::ChangeFatigueMemberId),
    ChangeFatigueDetailCategory(change_fatigue_detail_category::ChangeFatigueDetailCategory),
    ChangeFatigueDeltaSigmaC(change_fatigue_delta_sigma_c::ChangeFatigueDeltaSigmaC),
    ChangeFatigueDeltaSigmaEd(change_fatigue_delta_sigma_ed::ChangeFatigueDeltaSigmaEd),
    ChangeFatigueNCycles(change_fatigue_n_cycles::ChangeFatigueNCycles),
    ChangeFatigueM1(change_fatigue_m1::ChangeFatigueM1),
    ChangeFatigueM2(change_fatigue_m2::ChangeFatigueM2),
}
