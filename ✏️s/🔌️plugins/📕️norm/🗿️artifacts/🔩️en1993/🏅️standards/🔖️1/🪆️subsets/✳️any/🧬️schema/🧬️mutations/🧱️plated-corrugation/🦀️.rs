//! 🧱️ EN 1993 plated panel mutation leaves: corrugation flat, corrugation projection, corrugation depth and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️change-plated-corrugation-flat/🦀️.rs"]
pub mod change_plated_corrugation_flat;
#[path = "../🧱️change-plated-corr-projection/🦀️.rs"]
pub mod change_plated_corr_projection;
#[path = "../🧱️change-plated-corrugation-depth/🦀️.rs"]
pub mod change_plated_corrugation_depth;
#[path = "../🧱️change-plated-web-height/🦀️.rs"]
pub mod change_plated_web_height;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🧱️plated-corrugation` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum PlatedCorrugationMutation {
    ChangePlatedCorrugationFlat(change_plated_corrugation_flat::ChangePlatedCorrugationFlat),
    ChangePlatedCorrProjection(change_plated_corr_projection::ChangePlatedCorrProjection),
    ChangePlatedCorrugationDepth(change_plated_corrugation_depth::ChangePlatedCorrugationDepth),
    ChangePlatedWebHeight(change_plated_web_height::ChangePlatedWebHeight),
}
//#endregion 🔖️Group
