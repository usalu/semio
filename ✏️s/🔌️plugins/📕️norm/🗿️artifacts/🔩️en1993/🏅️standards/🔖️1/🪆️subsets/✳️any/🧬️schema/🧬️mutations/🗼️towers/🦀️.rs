//! 🗼️ EN 1993 towers mutation leaves.

//#region 🪢️Mounts
#![allow(async_fn_in_trait)]
#[path = "../➕️insert-pile/🦀️.rs"]
pub mod insert_pile;
#[path = "../➕️insert-tower-leg/🦀️.rs"]
pub mod insert_tower_leg;
#[path = "../➖️remove-pile/🦀️.rs"]
pub mod remove_pile;
#[path = "../➖️remove-tower-leg/🦀️.rs"]
pub mod remove_tower_leg;
//#endregion 🪢️Mounts


extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🗼️towers` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum TowersMutation {
    InsertTowerLeg(insert_tower_leg::InsertTowerLeg),
    RemoveTowerLeg(remove_tower_leg::RemoveTowerLeg),
    InsertPile(insert_pile::InsertPile),
    RemovePile(remove_pile::RemovePile),
}
//#endregion 🔖️Group
