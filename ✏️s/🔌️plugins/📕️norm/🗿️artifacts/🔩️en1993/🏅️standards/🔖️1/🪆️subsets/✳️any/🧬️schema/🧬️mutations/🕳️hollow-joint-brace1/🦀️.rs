//! 🕳️ EN 1993 hollow joint mutation leaves: brace1 width, brace1 height, brace1 thickness and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🕳️change-hollow-brace1-width/🦀️.rs"]
pub mod change_hollow_brace1_width;
#[path = "../🕳️change-hollow-brace1-height/🦀️.rs"]
pub mod change_hollow_brace1_height;
#[path = "../🕳️change-hollow-brace1-thickness/🦀️.rs"]
pub mod change_hollow_brace1_thickness;
#[path = "../🕳️change-hollow-brace1-angle/🦀️.rs"]
pub mod change_hollow_brace1_angle;
#[path = "../🕳️change-hollow-brace1-force/🦀️.rs"]
pub mod change_hollow_brace1_force;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🕳️hollow-joint-brace1` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum HollowJointBrace1Mutation {
    ChangeHollowBrace1Width(change_hollow_brace1_width::ChangeHollowBrace1Width),
    ChangeHollowBrace1Height(change_hollow_brace1_height::ChangeHollowBrace1Height),
    ChangeHollowBrace1Thickness(change_hollow_brace1_thickness::ChangeHollowBrace1Thickness),
    ChangeHollowBrace1Angle(change_hollow_brace1_angle::ChangeHollowBrace1Angle),
    ChangeHollowBrace1Force(change_hollow_brace1_force::ChangeHollowBrace1Force),
}
//#endregion 🔖️Group
