//! 🏗️ EN 1998 foundations mutation leaves: retaining-wall.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🧱️insert-retaining-wall/🦀️.rs"]
pub mod insert_retaining_wall;
#[path = "../➖️remove-retaining-wall/🦀️.rs"]
pub mod remove_retaining_wall;
#[path = "../✏️change-retaining-wall-height-m/🦀️.rs"]
pub mod change_retaining_wall_height_m;
#[path = "../✏️change-retaining-wall-phi-deg/🦀️.rs"]
pub mod change_retaining_wall_phi_deg;
#[path = "../✏️change-retaining-wall-soil-gamma/🦀️.rs"]
pub mod change_retaining_wall_soil_gamma;
#[path = "../✏️change-retaining-wall-r/🦀️.rs"]
pub mod change_retaining_wall_r;
#[path = "../✏️change-retaining-wall-h-rd-n-per-m/🦀️.rs"]
pub mod change_retaining_wall_h_rd_n_per_m;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the retaining wall mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum RetainingWallMutation {
    InsertRetainingWall(insert_retaining_wall::InsertRetainingWall),
    RemoveRetainingWall(remove_retaining_wall::RemoveRetainingWall),
    ChangeRetainingWallHeightM(change_retaining_wall_height_m::ChangeRetainingWallHeightM),
    ChangeRetainingWallPhiDeg(change_retaining_wall_phi_deg::ChangeRetainingWallPhiDeg),
    ChangeRetainingWallSoilGamma(change_retaining_wall_soil_gamma::ChangeRetainingWallSoilGamma),
    ChangeRetainingWallR(change_retaining_wall_r::ChangeRetainingWallR),
    ChangeRetainingWallHRdNPerM(change_retaining_wall_h_rd_n_per_m::ChangeRetainingWallHRdNPerM),
}
