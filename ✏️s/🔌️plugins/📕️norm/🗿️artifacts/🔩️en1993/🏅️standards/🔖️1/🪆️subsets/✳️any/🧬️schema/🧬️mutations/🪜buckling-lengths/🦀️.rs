//! 🪜 BucklingLength mutation leaves: insert, remove and one set-field kind per settable field.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-buckling-length-member-id/🦀️.rs"]
pub mod change_buckling_length_member_id;
#[path = "../🧱️change-buckling-length-beam-stiffness-b/🦀️.rs"]
pub mod change_buckling_length_beam_stiffness_b;
#[path = "../🧱️change-buckling-length-column-stiffness-b/🦀️.rs"]
pub mod change_buckling_length_column_stiffness_b;
#[path = "../🧱️change-buckling-length-beam-stiffness-a/🦀️.rs"]
pub mod change_buckling_length_beam_stiffness_a;
#[path = "../🧱️change-buckling-length-column-stiffness-a/🦀️.rs"]
pub mod change_buckling_length_column_stiffness_a;
#[path = "../📏️change-buckling-length-restraint-b/🦀️.rs"]
pub mod change_buckling_length_restraint_b;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_buckling_lengths_2::{change_buckling_length_restraint_a, change_buckling_length_sway, change_buckling_length_plane, insert_buckling_length, remove_buckling_length};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🪜buckling-lengths` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum BucklingLengthsMutation {
    ChangeBucklingLengthRestraintB(change_buckling_length_restraint_b::ChangeBucklingLengthRestraintB),
    ChangeBucklingLengthMemberId(change_buckling_length_member_id::ChangeBucklingLengthMemberId),
    ChangeBucklingLengthBeamStiffnessB(change_buckling_length_beam_stiffness_b::ChangeBucklingLengthBeamStiffnessB),
    ChangeBucklingLengthColumnStiffnessB(change_buckling_length_column_stiffness_b::ChangeBucklingLengthColumnStiffnessB),
    ChangeBucklingLengthBeamStiffnessA(change_buckling_length_beam_stiffness_a::ChangeBucklingLengthBeamStiffnessA),
    ChangeBucklingLengthColumnStiffnessA(change_buckling_length_column_stiffness_a::ChangeBucklingLengthColumnStiffnessA),
}
//#endregion 🔖️Group
