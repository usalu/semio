//! 🥶️ EN 1993 cold-formed member mutation leaves: support reaction, support length, crippling category and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🥶️change-cf-support-reaction/🦀️.rs"]
pub mod change_cf_support_reaction;
#[path = "../🥶️change-cf-support-length/🦀️.rs"]
pub mod change_cf_support_length;
#[path = "../🥶️change-cf-crippling-category/🦀️.rs"]
pub mod change_cf_crippling_category;
#[path = "../🥶️change-cf-stiffened-support/🦀️.rs"]
pub mod change_cf_stiffened_support;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_cold_support_more::{change_cf_bending_moment, change_cf_moment_resistance, change_cf_sheeting_stiffness, change_cf_required_restraint_stiff};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🥶️cold-formed-support` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum ColdFormedSupportMutation {
    ChangeCfSupportReaction(change_cf_support_reaction::ChangeCfSupportReaction),
    ChangeCfSupportLength(change_cf_support_length::ChangeCfSupportLength),
    ChangeCfCripplingCategory(change_cf_crippling_category::ChangeCfCripplingCategory),
    ChangeCfStiffenedSupport(change_cf_stiffened_support::ChangeCfStiffenedSupport),
}
//#endregion 🔖️Group
