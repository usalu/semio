//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-plated-flange-thickness/🦀️.rs"]
pub mod change_plated_flange_thickness;
#[path = "../🧱️change-plated-flange-width/🦀️.rs"]
pub mod change_plated_flange_width;
#[path = "../🧱️change-plated-flange-fy/🦀️.rs"]
pub mod change_plated_flange_fy;
#[path = "../🧱️change-plated-longitudinal-offset/🦀️.rs"]
pub mod change_plated_longitudinal_offset;
#[path = "../🧱️change-plated-longitudinal-inertia/🦀️.rs"]
pub mod change_plated_longitudinal_inertia;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧱️plated-patch-more` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum PlatedPatchMoreMutation {
    ChangePlatedFlangeThickness(change_plated_flange_thickness::ChangePlatedFlangeThickness),
    ChangePlatedFlangeWidth(change_plated_flange_width::ChangePlatedFlangeWidth),
    ChangePlatedFlangeFy(change_plated_flange_fy::ChangePlatedFlangeFy),
    ChangePlatedLongitudinalOffset(change_plated_longitudinal_offset::ChangePlatedLongitudinalOffset),
    ChangePlatedLongitudinalInertia(change_plated_longitudinal_inertia::ChangePlatedLongitudinalInertia),
}
//#endregion 🔖️Group
