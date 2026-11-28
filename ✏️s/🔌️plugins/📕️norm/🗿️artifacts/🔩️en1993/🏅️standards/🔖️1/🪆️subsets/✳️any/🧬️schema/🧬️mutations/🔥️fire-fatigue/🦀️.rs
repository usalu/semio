//! 🔥️ EN 1993 fire fatigue mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕️insert-bridge-fatigue/🦀️.rs"]
pub mod insert_bridge_fatigue;
#[path = "../➕️insert-fatigue-detail/🦀️.rs"]
pub mod insert_fatigue_detail;
#[path = "../➕️insert-fire-exposure/🦀️.rs"]
pub mod insert_fire_exposure;
#[path = "../➖️remove-bridge-fatigue/🦀️.rs"]
pub mod remove_bridge_fatigue;
#[path = "../➖️remove-fatigue-detail/🦀️.rs"]
pub mod remove_fatigue_detail;
#[path = "../➖️remove-fire-exposure/🦀️.rs"]
pub mod remove_fire_exposure;
//#endregion 🪢️Mounts

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🔥️fire-fatigue` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum FireFatigueMutation {
    InsertFatigueDetail(insert_fatigue_detail::InsertFatigueDetail),
    RemoveFatigueDetail(remove_fatigue_detail::RemoveFatigueDetail),
    InsertFireExposure(insert_fire_exposure::InsertFireExposure),
    RemoveFireExposure(remove_fire_exposure::RemoveFireExposure),
    InsertBridgeFatigue(insert_bridge_fatigue::InsertBridgeFatigue),
    RemoveBridgeFatigue(remove_bridge_fatigue::RemoveBridgeFatigue),
}
//#endregion 🔖️Group
