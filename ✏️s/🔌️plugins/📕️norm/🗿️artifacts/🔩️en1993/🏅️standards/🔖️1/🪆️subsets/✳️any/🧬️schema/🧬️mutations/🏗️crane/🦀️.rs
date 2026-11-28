//! 🏗️ EN 1993 crane runway mutation leaves: member id, wheel contact length, dispersion and more.

#![allow(async_fn_in_trait)]

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as protocol;
extern crate semio_os_kernel as store;
extern crate semio_framework_schema as framework_schema;
extern crate semio_framework_value_derive as value_derive;

//#region 🪢️Mounts
#[path = "../🏗️change-crane-member-id/🦀️.rs"]
pub mod change_crane_member_id;
#[path = "../🏗️change-crane-wheel-contact-length/🦀️.rs"]
pub mod change_crane_wheel_contact_length;
#[path = "../🏗️change-crane-dispersion/🦀️.rs"]
pub mod change_crane_dispersion;
#[path = "../🏗️change-crane-web-thickness/🦀️.rs"]
pub mod change_crane_web_thickness;
//#endregion 🪢️Mounts

pub use semio_s_artifact_norm_en1993_mut_crane_more::{change_crane_fy, change_crane_phi, change_crane_max_wheel_load, change_crane_load_factor};

//#region 🔖️Group
extern crate semio_os_kernel as semio_os_command;
use semio_s_artifact_norm_en1993_diff::En1993Diff;
use semio_s_artifact_norm_en1993_model::En1993Snapshot;

/// 🧩️ Dispatch group of the `🏗️crane` mutation leaves; its root aggregate forwards to it by wire tag.
#[derive(Clone, Debug, PartialEq, dsl::Mutations, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "test-support"), derive(serde::Serialize, serde::Deserialize))]
#[mutations(snapshot = En1993Snapshot, diff = En1993Diff, schema = "s.norm-eurocode-structural.en1993", reference = En1993Snapshot, reference_diff = En1993Diff, group)]
#[value(wire_variants)]
pub enum CraneMutation {
    ChangeCraneMemberId(change_crane_member_id::ChangeCraneMemberId),
    ChangeCraneWheelContactLength(change_crane_wheel_contact_length::ChangeCraneWheelContactLength),
    ChangeCraneDispersion(change_crane_dispersion::ChangeCraneDispersion),
    ChangeCraneWebThickness(change_crane_web_thickness::ChangeCraneWebThickness),
}
//#endregion 🔖️Group
