//! 🗼️ EN 1998 bridges pier mutation leaves: pier height m, pier moment rd nm, pier shear rd n, deck length m, deck ei nm2.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-bridge-pier-height-m/🦀️.rs"]
pub mod change_bridge_pier_height_m;
#[path = "../✏️change-bridge-pier-moment-rd-nm/🦀️.rs"]
pub mod change_bridge_pier_moment_rd_nm;
#[path = "../✏️change-bridge-pier-shear-rd-n/🦀️.rs"]
pub mod change_bridge_pier_shear_rd_n;
#[path = "../✏️change-bridge-importance-class/🦀️.rs"]
pub mod change_bridge_importance_class;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1998_mut_bridges_pier_more::{change_bridge_vertical_period_s, change_bridge_pier_cracked_inertia_ratio, change_bridge_deck_length_m, change_bridge_deck_ei_nm2, change_tower_ei_nm2};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the bridges pier mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BridgesPierMutation {
    ChangeBridgePierHeightM(change_bridge_pier_height_m::ChangeBridgePierHeightM),
    ChangeBridgePierMomentRdNm(change_bridge_pier_moment_rd_nm::ChangeBridgePierMomentRdNm),
    ChangeBridgePierShearRdN(change_bridge_pier_shear_rd_n::ChangeBridgePierShearRdN),
    ChangeBridgeImportanceClass(change_bridge_importance_class::ChangeBridgeImportanceClass),
}
