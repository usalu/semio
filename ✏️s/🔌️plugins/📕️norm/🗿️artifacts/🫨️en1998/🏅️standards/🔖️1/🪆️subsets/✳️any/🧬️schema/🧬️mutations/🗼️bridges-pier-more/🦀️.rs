//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-bridge-vertical-period-s/🦀️.rs"]
pub mod change_bridge_vertical_period_s;
#[path = "../✏️change-bridge-pier-cracked-inertia-ratio/🦀️.rs"]
pub mod change_bridge_pier_cracked_inertia_ratio;
#[path = "../✏️change-bridge-deck-length-m/🦀️.rs"]
pub mod change_bridge_deck_length_m;
#[path = "../✏️change-bridge-deck-ei-nm2/🦀️.rs"]
pub mod change_bridge_deck_ei_nm2;
#[path = "../✏️change-tower-ei-nm2/🦀️.rs"]
pub mod change_tower_ei_nm2;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the bridges pier more mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BridgesPierMoreMutation {
    ChangeBridgeVerticalPeriodS(change_bridge_vertical_period_s::ChangeBridgeVerticalPeriodS),
    ChangeBridgePierCrackedInertiaRatio(change_bridge_pier_cracked_inertia_ratio::ChangeBridgePierCrackedInertiaRatio),
    ChangeBridgeDeckLengthM(change_bridge_deck_length_m::ChangeBridgeDeckLengthM),
    ChangeBridgeDeckEiNm2(change_bridge_deck_ei_nm2::ChangeBridgeDeckEiNm2),
    ChangeTowerEiNm2(change_tower_ei_nm2::ChangeTowerEiNm2),
}
