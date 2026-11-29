//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../⏱️change-fire-duration/🦀️.rs"]
pub mod change_fire_duration;
#[path = "../⛽change-fire-load-density-qf/🦀️.rs"]
pub mod change_fire_load_density_qf;
#[path = "../🔥change-fire-mode/🦀️.rs"]
pub mod change_fire_mode;
#[path = "../🏢change-fire-occupancy/🦀️.rs"]
pub mod change_fire_occupancy;
#[path = "../🧯change-fire-load-basis/🦀️.rs"]
pub mod change_fire_load_basis;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the fire more mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum FireMoreMutation {
    ChangeFireMode(change_fire_mode::ChangeFireMode),
    ChangeFireLoadBasis(change_fire_load_basis::ChangeFireLoadBasis),
    ChangeFireDuration(change_fire_duration::ChangeFireDuration),
    ChangeFireOccupancy(change_fire_occupancy::ChangeFireOccupancy),
    ChangeFireLoadDensityQf(change_fire_load_density_qf::ChangeFireLoadDensityQf),
}
