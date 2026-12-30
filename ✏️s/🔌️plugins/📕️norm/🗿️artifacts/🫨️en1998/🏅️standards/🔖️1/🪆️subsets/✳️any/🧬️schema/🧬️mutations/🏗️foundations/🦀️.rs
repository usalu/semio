//! 🏗️ EN 1998 foundations mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🪨insert-foundation/🦀️.rs"]
pub mod insert_foundation;
#[path = "../➖️remove-foundation/🦀️.rs"]
pub mod remove_foundation;
#[path = "../✏️change-foundation-supported-building-id/🦀️.rs"]
pub mod change_foundation_supported_building_id;
#[path = "../✏️change-tie-beam-foundation-b-id/🦀️.rs"]
pub mod change_tie_beam_foundation_b_id;
#[path = "../✏️change-tie-beam-foundation-a-id/🦀️.rs"]
pub mod change_tie_beam_foundation_a_id;
#[path = "../✏️change-tie-beam-displacement-limit-source/🦀️.rs"]
pub mod change_tie_beam_displacement_limit_source;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1998_mut_foundations_foundation::{change_foundation_k_soil};

pub use semio_s_artifact_norm_en1998_mut_retaining_wall::{change_retaining_wall_h_rd_n_per_m, change_retaining_wall_height_m, change_retaining_wall_phi_deg, change_retaining_wall_r, change_retaining_wall_soil_gamma, insert_retaining_wall, remove_retaining_wall};

pub use semio_s_artifact_norm_en1998_mut_foundations_liq::{change_foundation_liq_n160, change_foundation_liq_fines_percent, change_foundation_liq_depth_m, change_foundation_liq_water_depth_m, change_foundation_liq_unit_wt_n_m3, change_foundation_liq_magnitude};

pub use semio_s_artifact_norm_en1998_mut_foundations_bearing::{change_foundation_liq_layer_m, change_foundation_footing_width_m, change_foundation_bear_axial_n, change_foundation_bear_shear_n, change_foundation_bear_moment_nm, change_foundation_bearing_n_max_n, change_foundation_soil_phi_deg};

pub use semio_s_artifact_norm_en1998_mut_foundations_pile::{change_foundation_pile_diameter_m, change_foundation_pile_length_m, change_foundation_pile_modulus_pa, change_foundation_pile_ks_n_m3, change_foundation_pile_iface_m};

pub use semio_s_artifact_norm_en1998_mut_foundations_pile_head::{change_foundation_pile_head_shear_n, change_foundation_pile_head_fixed, change_foundation_pile_up_vs_m_s, change_foundation_pile_low_vs_m_s, change_foundation_pile_moment_rd_nm, change_foundation_pile_axial_load_n};

pub use semio_s_artifact_norm_en1998_mut_foundations_soil::{change_soil_layer_foundation_id, change_soil_layer_thickness_m, change_soil_unit_wt_n_m3, change_soil_layer_vs_m_s, change_soil_layer_n1_60, change_soil_layer_fines_percent, insert_soil_layer, remove_soil_layer};

pub use semio_s_artifact_norm_en1998_mut_foundations_water::{change_retaining_wall_water_height_m, change_retaining_wall_saturated_gamma, change_retaining_wall_permeability_m_s};

pub use semio_s_artifact_norm_en1998_mut_foundations_sliding::{change_foundation_base_friction_deg, change_foundation_base_pore_pressure_pa};

pub use semio_s_artifact_norm_en1998_mut_foundations_more::{change_seismic_slope_governing_layer_id, change_foundation_area_m2, change_foundation_p_rd_pa, change_foundation_passive_resistance_n, change_foundation_k_foundation};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the foundations mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum FoundationsMutation {
    InsertFoundation(insert_foundation::InsertFoundation),
    RemoveFoundation(remove_foundation::RemoveFoundation),
    ChangeFoundationSupportedBuildingId(change_foundation_supported_building_id::ChangeFoundationSupportedBuildingId),
    ChangeTieBeamFoundationBId(change_tie_beam_foundation_b_id::ChangeTieBeamFoundationBId),
    ChangeTieBeamFoundationAId(change_tie_beam_foundation_a_id::ChangeTieBeamFoundationAId),
    ChangeTieBeamDisplacementLimitSource(change_tie_beam_displacement_limit_source::ChangeTieBeamDisplacementLimitSource),
}
