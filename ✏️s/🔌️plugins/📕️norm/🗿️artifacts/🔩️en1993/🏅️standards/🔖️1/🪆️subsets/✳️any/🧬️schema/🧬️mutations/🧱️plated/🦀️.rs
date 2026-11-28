//! 🧱️ EN 1993 plated panel mutation leaves: a, b, thickness and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-plated-a/🦀️.rs"]
pub mod change_plated_a;
#[path = "../🧱️change-plated-b/🦀️.rs"]
pub mod change_plated_b;
#[path = "../🧱️change-plated-thickness/🦀️.rs"]
pub mod change_plated_thickness;
#[path = "../🧱️change-plated-fy/🦀️.rs"]
pub mod change_plated_fy;
#[path = "../🧱️change-plated-k-sigma/🦀️.rs"]
pub mod change_plated_k_sigma;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧱️plated` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum PlatedMutation {
    ChangePlatedA(change_plated_a::ChangePlatedA),
    ChangePlatedB(change_plated_b::ChangePlatedB),
    ChangePlatedThickness(change_plated_thickness::ChangePlatedThickness),
    ChangePlatedFy(change_plated_fy::ChangePlatedFy),
    ChangePlatedKSigma(change_plated_k_sigma::ChangePlatedKSigma),
}
//#endregion 🔖️Group
