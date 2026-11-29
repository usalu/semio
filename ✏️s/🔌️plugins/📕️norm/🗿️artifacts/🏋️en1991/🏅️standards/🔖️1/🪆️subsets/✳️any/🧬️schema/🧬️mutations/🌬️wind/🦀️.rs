//! 🌬️ EN 1991 wind mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏢change-air-density/🦀️.rs"]
pub mod change_air_density;
#[path = "../🏝️change-coast-or-island/🦀️.rs"]
pub mod change_coast_or_island;
#[path = "../🌬️change-en-vb/🦀️.rs"]
pub mod change_en_vb;
#[path = "../📏change-mixed-terrain-distance/🦀️.rs"]
pub mod change_mixed_terrain_distance;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1991_mut_wind_more::{change_mixed_terrain_upwind, change_orography_factor, change_terrain_category, change_wind_zone};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the wind mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum WindMutation {
    ChangeEnVb(change_en_vb::ChangeEnVb),
    ChangeMixedTerrainDistance(change_mixed_terrain_distance::ChangeMixedTerrainDistance),
    ChangeCoastOrIsland(change_coast_or_island::ChangeCoastOrIsland),
    ChangeAirDensity(change_air_density::ChangeAirDensity),
}
