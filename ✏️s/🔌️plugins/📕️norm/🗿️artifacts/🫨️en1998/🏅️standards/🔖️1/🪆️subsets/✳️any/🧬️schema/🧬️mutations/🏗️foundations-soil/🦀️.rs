//! 🏗️ EN 1998 foundations soil mutation leaves: foundation id, thickness m, unit weight n m3.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-soil-layer-foundation-id/🦀️.rs"]
pub mod change_soil_layer_foundation_id;
#[path = "../✏️change-soil-layer-thickness-m/🦀️.rs"]
pub mod change_soil_layer_thickness_m;
#[path = "../✏️change-soil-unit-wt-nm3/🦀️.rs"]
pub mod change_soil_unit_wt_n_m3;
#[path = "../✏️change-soil-layer-vs-ms/🦀️.rs"]
pub mod change_soil_layer_vs_m_s;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1998_mut_foundations_soil_more::{change_soil_layer_n1_60, change_soil_layer_fines_percent, insert_soil_layer, remove_soil_layer};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the foundations soil mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum FoundationsSoilMutation {
    ChangeSoilLayerFoundationId(change_soil_layer_foundation_id::ChangeSoilLayerFoundationId),
    ChangeSoilLayerThicknessM(change_soil_layer_thickness_m::ChangeSoilLayerThicknessM),
    ChangeSoilUnitWtNM3(change_soil_unit_wt_n_m3::ChangeSoilUnitWtNM3),
    ChangeSoilLayerVsMS(change_soil_layer_vs_m_s::ChangeSoilLayerVsMS),
}
