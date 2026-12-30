//! 🏗️ EN 1998 foundations water mutation leaves: water height m, saturated gamma, permeability m s.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../✏️change-retaining-wall-water-height-m/🦀️.rs"]
pub mod change_retaining_wall_water_height_m;
#[path = "../✏️change-retaining-wall-saturated-gamma/🦀️.rs"]
pub mod change_retaining_wall_saturated_gamma;
#[path = "../✏️change-retaining-wall-permeability-ms/🦀️.rs"]
pub mod change_retaining_wall_permeability_m_s;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the foundations water mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum FoundationsWaterMutation {
    ChangeRetainingWallWaterHeightM(change_retaining_wall_water_height_m::ChangeRetainingWallWaterHeightM),
    ChangeRetainingWallSaturatedGamma(change_retaining_wall_saturated_gamma::ChangeRetainingWallSaturatedGamma),
    ChangeRetainingWallPermeabilityMS(change_retaining_wall_permeability_m_s::ChangeRetainingWallPermeabilityMS),
}
