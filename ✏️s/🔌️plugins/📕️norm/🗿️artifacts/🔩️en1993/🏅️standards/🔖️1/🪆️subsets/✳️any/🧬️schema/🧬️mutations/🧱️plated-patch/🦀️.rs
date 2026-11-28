//! 🧱️ EN 1993 plated panel mutation leaves: patch type, patch force, patch length and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-plated-patch-type/🦀️.rs"]
pub mod change_plated_patch_type;
#[path = "../🧱️change-plated-patch-force/🦀️.rs"]
pub mod change_plated_patch_force;
#[path = "../🧱️change-plated-patch-length/🦀️.rs"]
pub mod change_plated_patch_length;
#[path = "../🧱️change-plated-patch-offset/🦀️.rs"]
pub mod change_plated_patch_offset;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_plated_patch_more::{change_plated_flange_thickness, change_plated_flange_width, change_plated_flange_fy, change_plated_longitudinal_offset, change_plated_longitudinal_inertia};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧱️plated-patch` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum PlatedPatchMutation {
    ChangePlatedPatchType(change_plated_patch_type::ChangePlatedPatchType),
    ChangePlatedPatchForce(change_plated_patch_force::ChangePlatedPatchForce),
    ChangePlatedPatchLength(change_plated_patch_length::ChangePlatedPatchLength),
    ChangePlatedPatchOffset(change_plated_patch_offset::ChangePlatedPatchOffset),
}
//#endregion 🔖️Group
