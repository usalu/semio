//! 🗼️ EN 1998 bridges towers mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🛑️change-bridge-v-rd-n/🦀️.rs"]
pub mod change_bridge_v_rd_n;
#[path = "../🌉insert-bridge/🦀️.rs"]
pub mod insert_bridge;
#[path = "../➖️remove-bridge/🦀️.rs"]
pub mod remove_bridge;
#[path = "../✏️change-bridge-period-ratio/🦀️.rs"]
pub mod change_bridge_period_ratio;
#[path = "../✏️change-bridge-fundamental-period-s/🦀️.rs"]
pub mod change_bridge_fundamental_period_s;
#[path = "../✏️change-bridge-bearing-d-rd-m/🦀️.rs"]
pub mod change_bridge_bearing_d_rd_m;
#[path = "../✏️change-bridge-bearing-offset-m/🦀️.rs"]
pub mod change_bridge_bearing_offset_m;
#[path = "../✏️change-bridge-permanent-gk-n/🦀️.rs"]
pub mod change_bridge_permanent_gk_n;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1998_mut_towers_bridge_tower::{change_tower_correlated_occupancy};

pub use semio_s_artifact_norm_en1998_mut_bridges_towers_tower::{change_tower_height_m, change_tower_is_chimney, change_tower_m_rd_nm, change_tower_permanent_gk_n, change_tower_q_nominal, insert_tower, remove_tower};

pub use semio_s_artifact_norm_en1998_mut_bridges_pier::{change_bridge_importance_class, change_bridge_vertical_period_s, change_bridge_pier_cracked_inertia_ratio, change_bridge_deck_ei_nm2, change_bridge_deck_length_m, change_bridge_pier_height_m, change_bridge_pier_moment_rd_nm, change_bridge_pier_shear_rd_n, change_tower_ei_nm2};

pub use semio_s_artifact_norm_en1998_mut_bridges_variables::{change_bridge_variable_category, change_bridge_variable_qk_n, insert_bridge_variable, remove_bridge_variable};

pub use semio_s_artifact_norm_en1998_mut_towers_variables::{change_tower_variable_category, change_tower_variable_qk_n, insert_tower_variable, remove_tower_variable};

pub use semio_s_artifact_norm_en1998_mut_bridges_piers::{change_pier_bridge_id, change_pier_x_m, change_pier_height_m, change_pier_section_b_m, change_pier_section_h_m, change_pier_modulus_mpa, change_pier_moment_rd_nm, change_pier_shear_rd_n, insert_pier, remove_pier, change_pier_reinforcement_ratio, change_pier_cover_m, change_pier_concrete_fck_mpa, change_pier_steel_fyk_mpa, change_pier_axial_load_n, change_pier_stiffness_basis};

pub use semio_s_artifact_norm_en1998_mut_bridges_bearings::{change_bearing_bridge_id, change_bearing_pier_id, change_bearing_device, change_bearing_x_m, change_bearing_stiffness_n_per_m, change_bearing_d_rd_m, change_bearing_offset_m, change_bearing_seat_length_m, change_bearing_min_support_m, insert_bearing, remove_bearing};

pub use semio_s_artifact_norm_en1998_mut_towers_foundation::{change_tower_base_rot_stiff_nm};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the bridges towers mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BridgesTowersMutation {
    InsertBridge(insert_bridge::InsertBridge),
    ChangeBridgeVRdN(change_bridge_v_rd_n::ChangeBridgeVRdN),
    RemoveBridge(remove_bridge::RemoveBridge),
    ChangeBridgePeriodRatio(change_bridge_period_ratio::ChangeBridgePeriodRatio),
    ChangeBridgeFundamentalPeriodS(change_bridge_fundamental_period_s::ChangeBridgeFundamentalPeriodS),
    ChangeBridgeBearingDRdM(change_bridge_bearing_d_rd_m::ChangeBridgeBearingDRdM),
    ChangeBridgeBearingOffsetM(change_bridge_bearing_offset_m::ChangeBridgeBearingOffsetM),
    ChangeBridgePermanentGkN(change_bridge_permanent_gk_n::ChangeBridgePermanentGkN),
}
