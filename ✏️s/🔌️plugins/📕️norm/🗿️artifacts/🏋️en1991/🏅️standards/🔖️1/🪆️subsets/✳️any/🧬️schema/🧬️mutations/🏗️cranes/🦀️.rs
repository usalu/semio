//! 🏗️ EN 1991 cranes mutation leaves.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../↔️change-assumed-crane-horizontal/🦀️.rs"]
pub mod change_assumed_crane_horizontal;
#[path = "../➖change-assumed-crane-wheel/🦀️.rs"]
pub mod change_assumed_crane_wheel;
#[path = "../🏗️change-crane-claimed/🦀️.rs"]
pub mod change_crane_claimed;
#[path = "../💥change-crane-class/🦀️.rs"]
pub mod change_crane_class;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1991_mut_cranes_more::{change_hoist_class, change_hoisting_speed, change_crane_x, change_crane_runway_length, change_crane_wheel_base};

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the cranes mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum CranesMutation {
    ChangeCraneClaimed(change_crane_claimed::ChangeCraneClaimed),
    ChangeCraneClass(change_crane_class::ChangeCraneClass),
    ChangeAssumedCraneWheel(change_assumed_crane_wheel::ChangeAssumedCraneWheel),
    ChangeAssumedCraneHorizontal(change_assumed_crane_horizontal::ChangeAssumedCraneHorizontal),
}
