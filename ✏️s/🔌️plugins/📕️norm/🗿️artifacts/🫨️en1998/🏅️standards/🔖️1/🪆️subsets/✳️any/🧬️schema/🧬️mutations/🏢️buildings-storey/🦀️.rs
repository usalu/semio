//! 🏢️ EN 1998 buildings mutation leaves: storey.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📏️change-storey-drift-xm/🦀️.rs"]
pub mod change_storey_drift_xm;
#[path = "../📐️change-storey-stiffness-x/🦀️.rs"]
pub mod change_storey_stiffness_x;
#[path = "../✏️change-storey-height-m/🦀️.rs"]
pub mod change_storey_height_m;
#[path = "../✏️change-storey-correlated-occupancy/🦀️.rs"]
pub mod change_storey_correlated_occupancy;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1998_mut_buildings_storey_more::{change_storey_stiffness_y, change_storey_centre_of_mass_x_m, change_storey_centre_of_mass_y_m, insert_storey, remove_storey};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1998_diff::En1998Diff;
use semio_s_artifact_norm_en1998_model::En1998Snapshot;

/// 🧩️ Dispatch for the buildings storey mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "test-support", serde(tag = "mutation", rename_all = "camelCase"))]
#[mutations(snapshot = En1998Snapshot, diff = En1998Diff, schema = "s.norm-eurocode-ground.en1998", reference = En1998Snapshot, reference_diff = En1998Diff, group)]
#[value(wire_variants, tag = "mutation", rename_all = "camelCase")]
pub enum BuildingsStoreyMutation {
    ChangeStoreyStiffnessX(change_storey_stiffness_x::ChangeStoreyStiffnessX),
    ChangeStoreyDriftXM(change_storey_drift_xm::ChangeStoreyDriftXM),
    ChangeStoreyHeightM(change_storey_height_m::ChangeStoreyHeightM),
    ChangeStoreyCorrelatedOccupancy(change_storey_correlated_occupancy::ChangeStoreyCorrelatedOccupancy),
}
