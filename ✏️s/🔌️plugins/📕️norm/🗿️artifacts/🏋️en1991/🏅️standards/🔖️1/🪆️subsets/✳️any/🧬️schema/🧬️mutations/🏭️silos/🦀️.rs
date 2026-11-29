//! 🏭️ EN 1991 silos mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../📦change-assumed-silo-patch/🦀️.rs"]
pub mod change_assumed_silo_patch;
#[path = "../🧱change-assumed-silo-wall-friction/🦀️.rs"]
pub mod change_assumed_silo_wall_friction;
#[path = "../🏭change-silo-claimed/🦀️.rs"]
pub mod change_silo_claimed;
#[path = "../⭕change-silo-hydraulic-radius/🦀️.rs"]
pub mod change_silo_hydraulic_radius;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1991_mut_silo_properties::{change_assumed_silo_pressure, change_silo_bulk_density, change_silo_height, change_silo_k, change_silo_mu};

pub use semio_s_artifact_norm_en1991_mut_silos_more::{change_silo_kind, change_silo_diameter, change_silo_eccentricity, change_silo_hopper_angle_deg};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the silos mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum SilosMutation {
    ChangeSiloClaimed(change_silo_claimed::ChangeSiloClaimed),
    ChangeSiloHydraulicRadius(change_silo_hydraulic_radius::ChangeSiloHydraulicRadius),
    ChangeAssumedSiloPatch(change_assumed_silo_patch::ChangeAssumedSiloPatch),
    ChangeAssumedSiloWallFriction(change_assumed_silo_wall_friction::ChangeAssumedSiloWallFriction),
}
