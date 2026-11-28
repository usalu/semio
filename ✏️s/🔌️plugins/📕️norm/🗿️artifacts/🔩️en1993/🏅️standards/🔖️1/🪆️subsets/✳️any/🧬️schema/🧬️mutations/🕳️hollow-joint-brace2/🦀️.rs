//! 🕳️ EN 1993 hollow joint mutation leaves: brace2 width, brace2 height, brace2 thickness and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🕳️change-hollow-brace2-width/🦀️.rs"]
pub mod change_hollow_brace2_width;
#[path = "../🕳️change-hollow-brace2-height/🦀️.rs"]
pub mod change_hollow_brace2_height;
#[path = "../🕳️change-hollow-brace2-thickness/🦀️.rs"]
pub mod change_hollow_brace2_thickness;
#[path = "../🕳️change-hollow-brace2-angle/🦀️.rs"]
pub mod change_hollow_brace2_angle;
#[path = "../🕳️change-hollow-brace2-force/🦀️.rs"]
pub mod change_hollow_brace2_force;
#[path = "../🕳️change-hollow-gap/🦀️.rs"]
pub mod change_hollow_gap;
#[path = "../🕳️change-hollow-brace-fy/🦀️.rs"]
pub mod change_hollow_brace_fy;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🕳️hollow-joint-brace2` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum HollowJointBrace2Mutation {
    ChangeHollowBrace2Width(change_hollow_brace2_width::ChangeHollowBrace2Width),
    ChangeHollowBrace2Height(change_hollow_brace2_height::ChangeHollowBrace2Height),
    ChangeHollowBrace2Thickness(change_hollow_brace2_thickness::ChangeHollowBrace2Thickness),
    ChangeHollowBrace2Angle(change_hollow_brace2_angle::ChangeHollowBrace2Angle),
    ChangeHollowBrace2Force(change_hollow_brace2_force::ChangeHollowBrace2Force),
    ChangeHollowGap(change_hollow_gap::ChangeHollowGap),
    ChangeHollowBraceFy(change_hollow_brace_fy::ChangeHollowBraceFy),
}
//#endregion 🔖️Group
