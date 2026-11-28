//! 🔩️ EN 1993 joint row mutation leaves: alpha factor, pitch to previous, bolts and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🔩️change-row-alpha-factor/🦀️.rs"]
pub mod change_row_alpha_factor;
#[path = "../🔩️change-row-pitch-to-previous/🦀️.rs"]
pub mod change_row_pitch_to_previous;
#[path = "../🔩️change-row-bolts/🦀️.rs"]
pub mod change_row_bolts;
#[path = "../🔩️change-row-bolt-diameter/🦀️.rs"]
pub mod change_row_bolt_diameter;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_joint_row_alpha_more::{change_row_bolt_stress_area, change_row_grip_length, change_row_bolt_class, change_row_group_with_previous};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔩️joint-row-alpha` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum JointRowAlphaMutation {
    ChangeRowAlphaFactor(change_row_alpha_factor::ChangeRowAlphaFactor),
    ChangeRowPitchToPrevious(change_row_pitch_to_previous::ChangeRowPitchToPrevious),
    ChangeRowBolts(change_row_bolts::ChangeRowBolts),
    ChangeRowBoltDiameter(change_row_bolt_diameter::ChangeRowBoltDiameter),
}
//#endregion 🔖️Group
