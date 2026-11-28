//! 🗼️ EN 1993 tower leg mutation leaves: kw factor, lateral force coefficient, permitted amplitude ratio and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🗼️change-tower-kw-factor/🦀️.rs"]
pub mod change_tower_kw_factor;
#[path = "../🗼️change-tower-lateral-force-coef/🦀️.rs"]
pub mod change_tower_lateral_force_coef;
#[path = "../🗼️change-tower-perm-amplitude-ratio/🦀️.rs"]
pub mod change_tower_perm_amplitude_ratio;
#[path = "../🗼️change-tower-ring-mode/🦀️.rs"]
pub mod change_tower_ring_mode;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_tower_kw_more::{change_tower_shell_thickness, change_tower_guy_area, change_tower_guy_angle, change_tower_guy_length};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🗼️tower-kw` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum TowerKwMutation {
    ChangeTowerKwFactor(change_tower_kw_factor::ChangeTowerKwFactor),
    ChangeTowerLateralForceCoef(change_tower_lateral_force_coef::ChangeTowerLateralForceCoef),
    ChangeTowerPermAmplitudeRatio(change_tower_perm_amplitude_ratio::ChangeTowerPermAmplitudeRatio),
    ChangeTowerRingMode(change_tower_ring_mode::ChangeTowerRingMode),
}
//#endregion 🔖️Group
