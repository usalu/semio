//! 🥶️ EN 1993 cold-formed member mutation leaves: b bar, thickness, k sigma and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🥶️change-cf-b-bar/🦀️.rs"]
pub mod change_cf_b_bar;
#[path = "../🥶️change-cf-thickness/🦀️.rs"]
pub mod change_cf_thickness;
#[path = "../🥶️change-cf-k-sigma/🦀️.rs"]
pub mod change_cf_k_sigma;
#[path = "../🥶️change-cf-psi/🦀️.rs"]
pub mod change_cf_psi;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_cold_formed_more::{change_cf_fy, change_cf_gross_resistance, change_cf_flange_width, change_cf_lip_length};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🥶️cold-formed` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum ColdFormedMutation {
    ChangeCfBBar(change_cf_b_bar::ChangeCfBBar),
    ChangeCfThickness(change_cf_thickness::ChangeCfThickness),
    ChangeCfKSigma(change_cf_k_sigma::ChangeCfKSigma),
    ChangeCfPsi(change_cf_psi::ChangeCfPsi),
}
//#endregion 🔖️Group
