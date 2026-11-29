//! more mutation leaves

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../➕change-hoist-class/🦀️.rs"]
pub mod change_hoist_class;
#[path = "../⏫change-hoisting-speed/🦀️.rs"]
pub mod change_hoisting_speed;
#[path = "../🏗️change-crane-x/🦀️.rs"]
pub mod change_crane_x;
#[path = "../📏change-crane-runway-length/🦀️.rs"]
pub mod change_crane_runway_length;
#[path = "../🛞change-crane-wheel-base/🦀️.rs"]
pub mod change_crane_wheel_base;
//#endregion 🪢️Mounts

extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1991_diff::En1991Diff;
use semio_s_artifact_norm_en1991_model::En1991Snapshot;

/// 🧩️ Dispatch for the cranes more mutation leaves.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(feature = "test-support", derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1991Snapshot, diff = En1991Diff, schema = "s.norm-eurocode.en1991", reference = En1991Snapshot, reference_diff = En1991Diff, group)]
#[value(wire_variants)]
pub enum CranesMoreMutation {
    ChangeCraneX(change_crane_x::ChangeCraneX),
    ChangeCraneRunwayLength(change_crane_runway_length::ChangeCraneRunwayLength),
    ChangeCraneWheelBase(change_crane_wheel_base::ChangeCraneWheelBase),
    ChangeHoistClass(change_hoist_class::ChangeHoistClass),
    ChangeHoistingSpeed(change_hoisting_speed::ChangeHoistingSpeed),
}
