//! 🏗 EN 1991 crane hoists mutation leaves: crane hoist, crane hoist rated load, crane hoist release device and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏗️change-crane-hoist-rated-load/🦀️.rs"]
pub mod change_crane_hoist_rated_load;
#[path = "../🏗️change-crane-hoist-release-fraction/🦀️.rs"]
pub mod change_crane_hoist_release_fraction;
#[path = "../🏗️change-crane-hoist-release-device/🦀️.rs"]
pub mod change_crane_hoist_release_device;
#[path = "../🏗️insert-crane-hoist/🦀️.rs"]
pub mod insert_crane_hoist;
#[path = "../🏗️remove-crane-hoist/🦀️.rs"]
pub mod remove_crane_hoist;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the crane hoists mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum CraneHoistsMutation {
    ChangeCraneHoistRatedLoad(change_crane_hoist_rated_load::ChangeCraneHoistRatedLoad),
    ChangeCraneHoistReleaseFraction(change_crane_hoist_release_fraction::ChangeCraneHoistReleaseFraction),
    ChangeCraneHoistReleaseDevice(change_crane_hoist_release_device::ChangeCraneHoistReleaseDevice),
    InsertCraneHoist(insert_crane_hoist::InsertCraneHoist),
    RemoveCraneHoist(remove_crane_hoist::RemoveCraneHoist),
}
