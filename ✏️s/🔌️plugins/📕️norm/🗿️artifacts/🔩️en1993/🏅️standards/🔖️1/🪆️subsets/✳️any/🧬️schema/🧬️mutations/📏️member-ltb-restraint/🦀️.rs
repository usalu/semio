//! 📏️ EN 1993 member mutation leaves: ltb restraint spacing, deflection limit ratio, toughness stress ratio.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📏️change-member-ltb-restraint-spacing/🦀️.rs"]
pub mod change_member_ltb_restraint_spacing;
#[path = "../📏️change-member-deflection-limit-ratio/🦀️.rs"]
pub mod change_member_deflection_limit_ratio;
#[path = "../📏️change-member-toughness-stress-ratio/🦀️.rs"]
pub mod change_member_toughness_stress_ratio;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `📏️member-ltb-restraint` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum MemberLtbRestraintMutation {
    ChangeMemberLtbRestraintSpacing(change_member_ltb_restraint_spacing::ChangeMemberLtbRestraintSpacing),
    ChangeMemberDeflectionLimitRatio(change_member_deflection_limit_ratio::ChangeMemberDeflectionLimitRatio),
    ChangeMemberToughnessStressRatio(change_member_toughness_stress_ratio::ChangeMemberToughnessStressRatio),
}
//#endregion 🔖️Group
