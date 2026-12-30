//! 🗼️ EN 1998 bridges-towers mutation leaves: tower.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../↪️change-tower-m-rd-nm/🦀️.rs"]
pub mod change_tower_m_rd_nm;
#[path = "../🗼insert-tower/🦀️.rs"]
pub mod insert_tower;
#[path = "../➖️remove-tower/🦀️.rs"]
pub mod remove_tower;
#[path = "../✏️change-tower-height-m/🦀️.rs"]
pub mod change_tower_height_m;
#[path = "../✏️change-tower-is-chimney/🦀️.rs"]
pub mod change_tower_is_chimney;
#[path = "../✏️change-tower-q-nominal/🦀️.rs"]
pub mod change_tower_q_nominal;
#[path = "../✏️change-tower-permanent-gk-n/🦀️.rs"]
pub mod change_tower_permanent_gk_n;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the bridges towers tower mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BridgesTowersTowerMutation {
    InsertTower(insert_tower::InsertTower),
    ChangeTowerMRdNm(change_tower_m_rd_nm::ChangeTowerMRdNm),
    RemoveTower(remove_tower::RemoveTower),
    ChangeTowerHeightM(change_tower_height_m::ChangeTowerHeightM),
    ChangeTowerIsChimney(change_tower_is_chimney::ChangeTowerIsChimney),
    ChangeTowerQNominal(change_tower_q_nominal::ChangeTowerQNominal),
    ChangeTowerPermanentGkN(change_tower_permanent_gk_n::ChangeTowerPermanentGkN),
}
