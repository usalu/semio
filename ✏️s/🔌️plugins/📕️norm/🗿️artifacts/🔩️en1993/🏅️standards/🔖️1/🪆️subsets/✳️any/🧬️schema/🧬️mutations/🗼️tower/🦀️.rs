//! 🗼️ EN 1993 tower leg mutation leaves: member id, force coefficient, dynamic factor and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🗼️change-tower-member-id/🦀️.rs"]
pub mod change_tower_member_id;
#[path = "../🗼️change-tower-force-coefficient/🦀️.rs"]
pub mod change_tower_force_coefficient;
#[path = "../🗼️change-tower-dynamic-factor/🦀️.rs"]
pub mod change_tower_dynamic_factor;
#[path = "../🗼️change-tower-lattice-kind/🦀️.rs"]
pub mod change_tower_lattice_kind;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_tower_more::{change_tower_slenderness, change_tower_diameter, change_tower_height, change_tower_bending_stiffness};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🗼️tower` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum TowerMutation {
    ChangeTowerMemberId(change_tower_member_id::ChangeTowerMemberId),
    ChangeTowerForceCoefficient(change_tower_force_coefficient::ChangeTowerForceCoefficient),
    ChangeTowerDynamicFactor(change_tower_dynamic_factor::ChangeTowerDynamicFactor),
    ChangeTowerLatticeKind(change_tower_lattice_kind::ChangeTowerLatticeKind),
}
//#endregion 🔖️Group
